//! How `HighlightText` divides its text.

/// Part of a text that no line break divides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    /// Whether it belongs to a match, and whether that starts or ends with it.
    pub marked: bool,
    pub starts: bool,
    pub ends: bool,
}

/// Divides `text` where a line may break, and where a match of `search` starts
/// or ends. Case does not matter.
#[must_use]
pub fn pieces(text: &str, search: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut end = 0;
    for (from, to) in matches(text, search) {
        divide(&text[end..from], false, &mut pieces);
        divide(&text[from..to], true, &mut pieces);
        end = to;
    }
    divide(&text[end..], false, &mut pieces);
    pieces
}

/// The byte ranges of the matches, which do not overlap.
fn matches(text: &str, search: &str) -> Vec<(usize, usize)> {
    if search.trim().is_empty() {
        return Vec::new();
    }
    let wanted = search.to_lowercase();
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(first) = text[from..].chars().next() {
        if let Some(length) = matching_prefix(&text[from..], &wanted) {
            found.push((from, from + length));
            from += length;
        } else {
            from += first.len_utf8();
        }
    }
    found
}

/// How many bytes of `text` read `wanted` in lowercase, which can be longer
/// or shorter than the text itself.
fn matching_prefix(text: &str, wanted: &str) -> Option<usize> {
    let mut rest = wanted;
    for (index, letter) in text.char_indices() {
        if rest.is_empty() {
            return Some(index);
        }
        for lower in letter.to_lowercase() {
            rest = rest.strip_prefix(lower)?;
        }
    }
    rest.is_empty().then_some(text.len())
}

/// Adds `text` in pieces: a word with the space after it, or one letter of a
/// script that is written without spaces.
fn divide(text: &str, marked: bool, pieces: &mut Vec<Piece>) {
    let first = pieces.len();
    let mut start = 0;
    let mut letters = text.char_indices().peekable();
    while let Some((index, letter)) = letters.next() {
        let end = index + letter.len_utf8();
        let breaks = match letters.peek() {
            None => true,
            Some(&(_, next)) => {
                !next.is_whitespace()
                    && (letter.is_whitespace()
                        || ((is_ideograph(letter) || is_ideograph(next))
                            && !opens(letter)
                            && !closes(next)))
            }
        };
        if breaks {
            let piece = &text[start..end];
            // Slint leaves a space at the end out of the width.
            let word = piece.trim_end();
            let spaces = piece[word.len()..].chars().map(|_| '\u{a0}');
            pieces.push(Piece {
                text: word.chars().chain(spaces).collect(),
                marked,
                starts: false,
                ends: false,
            });
            start = end;
        }
    }
    if let Some(piece) = pieces.get_mut(first) {
        piece.starts = marked;
    }
    if let Some(piece) = pieces[first..].last_mut() {
        piece.ends = marked;
    }
}

/// Han, Hiragana, Katakana and their punctuation. Hangul has spaces.
fn is_ideograph(letter: char) -> bool {
    matches!(letter, '\u{2e80}'..='\u{31ff}' | '\u{3400}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}' | '\u{ff00}'..='\u{ffef}' | '\u{20000}'..='\u{3ffff}')
}

/// What must not start a line.
fn closes(letter: char) -> bool {
    "、。，．！？：；）」』】〕》〉ー々ぁぃぅぇぉっゃゅょァィゥェォッャュョ)]},.!?:;…%"
        .contains(letter)
}

/// What must not end a line.
fn opens(letter: char) -> bool {
    "（「『【〔《〈([{".contains(letter)
}

#[cfg(test)]
mod tests {
    use super::pieces;

    /// The pieces, a match in brackets.
    fn shown(text: &str, search: &str) -> Vec<String> {
        pieces(text, search)
            .into_iter()
            .map(|piece| {
                let text = piece.text.replace('\u{a0}', "_");
                match (piece.marked, piece.starts, piece.ends) {
                    (false, false, false) => text,
                    (true, true, true) => format!("[{text}]"),
                    (true, true, false) => format!("[{text}"),
                    (true, false, true) => format!("{text}]"),
                    (true, false, false) => format!("-{text}"),
                    other => panic!("{other:?}"),
                }
            })
            .collect()
    }

    #[test]
    fn it_marks_every_match_whatever_the_case() {
        assert_eq!(
            shown("Proxy proxies", "PROX"),
            ["[Prox]", "y_", "[prox]", "ies"]
        );
        assert_eq!(shown("aaa", "aa"), ["[aa]", "a"]);
        assert_eq!(shown("no match", "  "), ["no_", "match"]);
        assert_eq!(shown("", "a"), [""; 0]);
        // Longer in lowercase than in uppercase.
        assert_eq!(shown("İstanbul", "i̇s"), ["[İs]", "tanbul"]);
    }

    #[test]
    fn a_match_can_span_words() {
        assert_eq!(
            shown("the system proxy", "system p"),
            ["the_", "[system_", "p]", "roxy"]
        );
    }

    #[test]
    fn lines_break_between_ideographs_but_not_before_punctuation() {
        assert_eq!(
            shown("系统代理，TUN 模式", "代理"),
            ["系", "统", "[代", "理]", "，", "TUN_", "模", "式"]
        );
        assert_eq!(shown("「代理」。", "x"), ["「代", "理」。"]);
    }
}
