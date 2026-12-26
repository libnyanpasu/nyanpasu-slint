use slint::fontique_012::fontique::{Collection, FallbackKey, GenericFamily, Script};

#[cfg(feature = "inter")]
mod inter {
    use std::cell::OnceCell;

    use slint::fontique_012::fontique::Blob;

    /// Inter 4 at the optical size of the web, 14pt. Medium and SemiBold cover Latin and
    /// Cyrillic; other scripts take a system font either way.
    const FILES: [&[u8]; 3] = [
        include_bytes!("../assets/Inter-Regular.ttf"),
        include_bytes!("../assets/Inter-Medium.ttf"),
        include_bytes!("../assets/Inter-SemiBold.ttf"),
    ];
    /// The family name inside the files, with the optical size. Slint matches
    /// it exactly and falls back to a system font without a word when it does
    /// not match.
    const FAMILY: &str = "Inter 14pt";

    thread_local! {
        /// Slint keeps a font collection for each thread with a platform.
        static REGISTERED: OnceCell<()> = const { OnceCell::new() };
    }

    pub(super) fn register() {
        REGISTERED.with(|registered| {
            registered.get_or_init(|| {
                let mut collection = slint::fontique_012::shared_collection();
                for font in FILES {
                    collection.register_fonts(Blob::from(font.to_vec()), None);
                }
            });
        });
    }

    pub(super) fn family() -> &'static str {
        if REGISTERED.with(|registered| registered.get().is_some()) {
            FAMILY
        } else {
            ""
        }
    }
}

/// The family for `Theme.font-family`: the bundled one once it is registered,
/// or the system's.
#[doc(hidden)]
#[must_use]
pub fn font_family() -> &'static str {
    #[cfg(feature = "inter")]
    return inter::family();
    #[cfg(not(feature = "inter"))]
    ""
}

/// Families with letters of one width, in the order of the web.
const MONO_FAMILIES: [&str; 9] = [
    "Cascadia Mono",
    "Fira Code",
    "SF Mono",
    "Menlo",
    "Monaco",
    "Consolas",
    "Liberation Mono",
    "Courier New",
    "Sarasa Mono SC",
];

/// The family for `Theme.mono-font-family`: the first the system has. Slint
/// takes one name, so a list as on the web would match nothing.
#[doc(hidden)]
#[must_use]
pub fn mono_font_family() -> String {
    let mut collection = slint::fontique_012::shared_collection();
    let named = MONO_FAMILIES
        .iter()
        .find_map(|name| collection.family_id(name));
    let family = named.or_else(|| collection.generic_families(GenericFamily::Monospace).next());
    family
        .and_then(|family| collection.family_name(family))
        .unwrap_or_default()
        .to_owned()
}

/// UI families for one form of the Han script and what is written with it.
struct CjkFamilies {
    /// The start of the application languages that use it.
    language: &'static str,
    names: &'static [&'static str],
}

/// Together these cover Chinese, Japanese and Korean on the supported systems.
const CJK_FAMILIES: [CjkFamilies; 4] = [
    CjkFamilies {
        language: "zh-cn",
        names: &[
            "Microsoft YaHei UI",
            "PingFang SC",
            "Noto Sans CJK SC",
            "Source Han Sans SC",
            "WenQuanYi Micro Hei",
        ],
    },
    CjkFamilies {
        language: "zh-tw",
        names: &[
            "Microsoft JhengHei UI",
            "PingFang TC",
            "Noto Sans CJK TC",
            "Source Han Sans TC",
        ],
    },
    CjkFamilies {
        language: "ja",
        names: &[
            "Yu Gothic UI",
            "Hiragino Sans",
            "Noto Sans CJK JP",
            "Source Han Sans JP",
        ],
    },
    CjkFamilies {
        language: "ko",
        names: &[
            "Malgun Gothic",
            "Apple SD Gothic Neo",
            "Noto Sans CJK KR",
            "Source Han Sans KR",
        ],
    },
];

/// Registers the bundled Inter, if the `inter` feature is on, and sets the CJK
/// fallbacks of the thread's font collection for `language`, the application's
/// language tag. Call it on the thread of the event loop once the Slint platform is
/// set, before
/// [`apply_theme!`](crate::apply_theme) and before any text is shaped.
pub fn configure_fonts(language: &str) {
    #[cfg(feature = "inter")]
    inter::register();
    set_font_language(language);
}

/// Changes the language [`configure_fonts`] chose the CJK fallbacks by.
pub fn set_font_language(language: &str) {
    let mut collection = slint::fontique_012::shared_collection();
    let (preferred, others) = cjk_families(language);
    set_cjk_fallbacks(&mut collection, &preferred, &others);
}

/// The families for `language`, and the rest. Any other language takes all as
/// the rest.
fn cjk_families(language: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let language = language.to_ascii_lowercase();
    let (preferred, others): (Vec<_>, Vec<_>) = CJK_FAMILIES
        .iter()
        .partition(|families| language.starts_with(families.language));
    let names = |families: Vec<&CjkFamilies>| {
        families
            .into_iter()
            .flat_map(|families| families.names.iter().copied())
            .collect()
    };
    (names(preferred), names(others))
}

/// Puts `preferred` before the system's own fallbacks of the CJK scripts and
/// `others` after them. Han characters look different by language, and a
/// system often picks the Japanese or Korean form for Chinese text; one family
/// also does not cover all of CJK.
pub fn set_cjk_fallbacks(collection: &mut Collection, preferred: &[&str], others: &[&str]) {
    let mut ids = |families: &[&str]| -> Vec<_> {
        families
            .iter()
            .filter_map(|name| collection.family_id(name))
            .collect()
    };
    let (preferred, others) = (ids(preferred), ids(others));
    for script in [*b"Hani", *b"Hira", *b"Kana", *b"Hang"] {
        let key = FallbackKey::new(Script::from_bytes(script), None);
        let mut fallbacks = preferred.clone();
        for family in collection.fallback_families(key).chain(others.clone()) {
            if !fallbacks.contains(&family) {
                fallbacks.push(family);
            }
        }
        collection.set_fallbacks(key, fallbacks.into_iter());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_application_language_chooses_the_han_form() {
        let first = |language| cjk_families(language).0.first().copied();
        assert_eq!(first("zh-CN"), Some("Microsoft YaHei UI"));
        assert_eq!(first("zh-tw"), Some("Microsoft JhengHei UI"));
        assert_eq!(first("ko"), Some("Malgun Gothic"));
        assert_eq!(first("en"), None);
        for language in ["zh-cn", "en"] {
            let (preferred, others) = cjk_families(language);
            assert_eq!(preferred.len() + others.len(), 17, "every family stays");
        }
    }
}
