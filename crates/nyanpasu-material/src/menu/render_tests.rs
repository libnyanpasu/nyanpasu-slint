//! Renders the menu windows with the software renderer, without an OS window.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use slint::{
    ComponentHandle as _, LogicalPosition,
    platform::{PointerEventButton, WindowEvent},
};

use super::{
    ChoiceDetail, DetailTone, Menu, MenuAnchor, MenuEvent, MenuIcon, MenuItem, MenuPage, Segment,
    Tile, TileAccent,
};
use crate::{
    Appearance, AppearanceMode, WindowTheme,
    motion::{POPUP_ENTER_DURATION, POPUP_EXIT_DURATION},
    placement::{Point, Rect},
    testing::{Snapshot, install_headless_platform},
    ui,
};

fn settle_enter(clock: &Cell<Duration>) {
    // Fire the zero-delay reveal trigger, then advance past the entrance animation.
    slint::platform::update_timers_and_animations();
    clock.set(clock.get() + POPUP_ENTER_DURATION + Duration::from_millis(20));
    slint::platform::update_timers_and_animations();
}

fn action(id: &str, label: &str, icon: MenuIcon) -> MenuItem {
    MenuItem::Action {
        id: id.into(),
        label: label.into(),
        icon,
        keeps_open: false,
        enabled: true,
    }
}

fn tile(id: &str, label: &str, icon: MenuIcon, checked: bool, accent: TileAccent) -> Tile {
    Tile {
        id: id.into(),
        label: label.into(),
        detail: String::new(),
        icon,
        checked,
        enabled: true,
        accent,
    }
}

fn nodes() -> MenuPage {
    let node = |index: usize| MenuItem::Choice {
        enabled: true,
        id: format!("node-{index}"),
        label: match index % 3 {
            0 => format!("香港 {index:02}"),
            1 => format!("東京 さくら {index:02}"),
            _ => format!("서울 {index:02}"),
        },
        selected: index == 20,
        pinned: index == 20,
        detail: match index % 4 {
            0 => ChoiceDetail::Text {
                text: "62 ms".into(),
                tone: DetailTone::Good,
            },
            1 => ChoiceDetail::Text {
                text: "245 ms".into(),
                tone: DetailTone::Slow,
            },
            2 => ChoiceDetail::Text {
                text: "超时".into(),
                tone: DetailTone::Bad,
            },
            _ => ChoiceDetail::Unknown,
        },
    };
    MenuPage {
        width: 224,
        fixed: vec![
            action("delay", "延迟测试", MenuIcon::Bolt),
            MenuItem::Separator,
        ],
        scroll: (0..60).map(node).collect(),
    }
}

fn root() -> MenuPage {
    MenuPage {
        width: 272,
        fixed: vec![
            MenuItem::Tiles(vec![
                tile(
                    "system-proxy",
                    "系统代理",
                    MenuIcon::NetworkPing,
                    true,
                    TileAccent::Primary,
                ),
                tile(
                    "tun",
                    "TUN 模式",
                    MenuIcon::SettingsEthernet,
                    false,
                    TileAccent::Tertiary,
                ),
            ]),
            MenuItem::Segments(
                ["规则", "全局", "直连"]
                    .into_iter()
                    .map(|label| Segment {
                        id: label.into(),
                        label: label.into(),
                        selected: label == "规则",
                    })
                    .collect(),
            ),
            MenuItem::Separator,
            MenuItem::Submenu {
                id: "proxies".into(),
                label: "选择代理".into(),
                icon: MenuIcon::Public,
                value: "香港 20 一个非常长的节点名称".into(),
                pinned: true,
                page: nodes(),
            },
            MenuItem::Error("系统代理开启失败".into()),
            action("exit", "退出", MenuIcon::ExitToApp),
        ],
        scroll: Vec::new(),
    }
}

/// A menu whose labels are the longest among the languages.
fn long_labels() -> MenuPage {
    MenuPage {
        width: 272,
        fixed: vec![
            MenuItem::Tiles(
                ["Системный прокси", "システムプロキシ"]
                    .into_iter()
                    .map(|label| {
                        tile(
                            label,
                            label,
                            MenuIcon::SettingsEthernet,
                            false,
                            TileAccent::Primary,
                        )
                    })
                    .collect(),
            ),
            MenuItem::Segments(
                ["Глобальный", "グローバル", "ダイレクト"]
                    .into_iter()
                    .map(|label| Segment {
                        id: label.into(),
                        label: label.into(),
                        selected: false,
                    })
                    .collect(),
            ),
            action("ja", "Clash Nyanpasu を再起動", MenuIcon::None),
            action("ru", "Перезапустить приложение", MenuIcon::None),
        ],
        scroll: Vec::new(),
    }
}

/// A cut label has other glyphs than one with room to spare.
fn long_labels_are_whole(theme: &WindowTheme, name: &str, clock: &Cell<Duration>) {
    let menu = Menu::new("Menu", *theme, |_| {});
    let draw = |page: MenuPage| {
        let width = f32::from(page.width);
        let work_area = Rect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let anchor = MenuAnchor {
            pointer: Point { x: 100, y: 100 },
            work_area,
            scale: 2.0,
        };
        menu.show(page, anchor).unwrap();
        settle_enter(clock);
        let window = menu.level(0);
        let size = (width, window.get_panel_height());
        let shot = Snapshot::take(window.window(), size, 2.0);
        // Per tile and per segment, then per action.
        let columns = |count: usize, spacing: f32, inset: f32, y: (f32, f32)| {
            let cell = (width - 12.0 + spacing) / count as f32;
            (0..count)
                .map(|index| {
                    let left = 6.0 + cell * index as f32;
                    let background = shot.at(left + cell / 2.0, y.0);
                    shot.marks((left + inset, left + cell - spacing - 6.0), y, background)
                })
                .collect::<Vec<_>>()
        };
        let marks = [
            columns(2, 8.0, 40.0, (18.0, 54.0)),
            columns(3, 2.0, 10.0, (76.0, 100.0)),
            columns(1, 0.0, 6.0, (112.0, 142.0)),
            columns(1, 0.0, 6.0, (148.0, 178.0)),
        ]
        .concat();
        (shot, marks)
    };
    let (shot, fitted) = draw(long_labels().widened(384));
    shot.save(&format!("menu-long-labels-{name}"));
    let mut roomy = long_labels();
    roomy.width = 604;
    let (_, whole) = draw(roomy);
    for (index, (fitted, whole)) in fitted.iter().zip(&whole).enumerate() {
        assert!(
            *whole > 100,
            "label {index} is drawn (fitted={fitted}, whole={whole})"
        );
        // The glyphs land on other fractions of a pixel.
        assert!(
            fitted.abs_diff(*whole) * 20 <= *whole,
            "label {index} is cut: {fitted} pixels instead of {whole}"
        );
    }
}

/// Delay text on a choice row must stay whole even when the node name is long.
fn choice_delays_are_never_elided(theme: &WindowTheme, name: &str, clock: &Cell<Duration>) {
    let menu = Menu::new("Menu", *theme, |_| {});
    let cases = [
        ("44 ms", DetailTone::Good, false, 38.0),
        ("43 ms", DetailTone::Good, true, 38.0),
        ("255 ms", DetailTone::Slow, false, 45.0),
        ("1250 ms", DetailTone::Bad, false, 52.0),
        ("超时", DetailTone::Bad, false, 28.0),
        ("Timeout", DetailTone::Bad, false, 50.0),
        ("タイムアウト", DetailTone::Bad, false, 76.0),
    ];
    let build = |width: u16, long_label: bool| MenuPage {
        width,
        fixed: Vec::new(),
        scroll: cases
            .iter()
            .enumerate()
            .map(|(index, &(delay, tone, pinned, _))| MenuItem::Choice {
                id: format!("node-{index}"),
                label: if long_label {
                    format!("香港 IEPL 专线 {index:02} | 0.5-1x | 超长节点名称测试")
                } else {
                    "A".into()
                },
                selected: index == 1,
                pinned,
                detail: ChoiceDetail::Text {
                    text: delay.into(),
                    tone,
                },
                enabled: true,
            })
            .collect(),
    };
    let draw = |page: MenuPage| {
        let width = f32::from(page.width);
        let anchor = MenuAnchor {
            pointer: Point { x: 100, y: 100 },
            work_area: Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            scale: 2.0,
        };
        menu.show(page, anchor).unwrap();
        settle_enter(clock);
        let window = menu.level(0);
        let size = (width, window.get_panel_height());
        let shot = Snapshot::take(window.window(), size, 2.0);
        let marks: Vec<usize> = cases
            .iter()
            .enumerate()
            .map(|(index, &(_, _, _, span))| {
                let top = 6.0 + index as f32 * 36.0;
                let background = shot.at(width - 10.0, top + 2.0);
                // Measure the right-aligned delay text only; short vs long
                // labels produce the same pixels when nothing is elided.
                shot.marks(
                    (width - 16.0 - span, width - 16.0),
                    (top + 6.0, top + 30.0),
                    background,
                )
            })
            .collect();
        (shot, marks)
    };

    let (shot, narrow) = draw(build(224, true));
    shot.save(&format!("menu-choice-delays-{name}"));
    let (_, roomy) = draw(build(420, false));
    for (index, (narrow, roomy)) in narrow.iter().zip(&roomy).enumerate() {
        assert!(
            *roomy > 40,
            "delay {:?} is drawn (narrow={narrow}, roomy={roomy})",
            cases[index].0
        );
        assert!(
            narrow.abs_diff(*roomy) * 20 <= *roomy,
            "delay {:?} was elided: {narrow} pixels instead of {roomy}",
            cases[index].0
        );
    }
}

#[test]
fn menus_cascade_and_render_in_both_modes() {
    let clock = install_headless_platform();

    for (mode, name) in [
        (AppearanceMode::Light, "light"),
        (AppearanceMode::Dark, "dark"),
    ] {
        let theme = WindowTheme::new(&Appearance {
            mode,
            ..Default::default()
        });
        let surface = match mode {
            AppearanceMode::Light => theme.light.surface,
            _ => theme.dark.surface,
        };

        long_labels_are_whole(&theme, name, &clock);
        choice_delays_are_never_elided(&theme, name, &clock);

        let events = Rc::new(RefCell::new(Vec::new()));
        let menu = Menu::new("Menu", theme, {
            let events = events.clone();
            move |event| events.borrow_mut().push(event)
        });
        for scale in [1.0, 1.5, 2.0] {
            menu.show(
                root(),
                MenuAnchor {
                    pointer: Point { x: 100, y: 100 },
                    work_area: Rect {
                        x: 0,
                        y: 0,
                        width: 1920,
                        height: (700.0 * scale) as i32,
                    },
                    scale,
                },
            )
            .unwrap();
            let window = menu.level(0);
            assert!(!window.get_revealed(), "root starts unrevealed before tick");
            assert!(
                window.get_enter_y() < 0.0,
                "root opening downward slides from above: {}",
                window.get_enter_y()
            );
            settle_enter(&clock);
            assert!(window.get_revealed(), "root reveals after enter tick");

            let shot = |window: &ui::MenuWindow| {
                let size = (window.get_panel_width(), window.get_panel_height());
                (Snapshot::take(window.window(), size, scale), size)
            };
            let (snapshot, _) = shot(&window);
            snapshot.assert_corners_transparent();
            let background = snapshot.at(6.0, 100.0);
            assert_eq!(
                (background.r, background.g, background.b, background.a),
                (surface.red(), surface.green(), surface.blue(), 255)
            );

            // The proxy row opens the node list, which starts at its selection.
            window.invoke_row_activated(3, 0);
            let nodes = menu.level(1);
            assert!(
                nodes.get_enter_x() < 0.0,
                "submenu opening to the right slides from left: {}",
                nodes.get_enter_x()
            );
            settle_enter(&clock);
            assert_eq!(nodes.get_panel_height(), 684.0);
            let (snapshot, (width, height)) = shot(&nodes);
            snapshot.assert_corners_transparent();
            assert!(
                nodes.get_scroll_y() < 0.0,
                "scrolled to the selection: {}",
                nodes.get_scroll_y()
            );
            snapshot.save(&format!("menu-nodes-{name}-{scale}"));
            // The selected row is in the middle of the list, with its check
            // mark on the left and its delay on the right.
            let middle = (height + 6.0 + 45.0 - 6.0) / 2.0;
            let row = (middle - 14.0, middle + 14.0);
            assert!(snapshot.marks((16.0, 36.0), row, background) > 20);
            assert!(snapshot.marks((width - 60.0, width - 14.0), row, background) > 20);

            let (snapshot, _) = shot(&window);
            snapshot.save(&format!("menu-root-{name}-{scale}"));

            assert!(menu.is_open());
            window.invoke_row_activated(0, 1);
            assert!(menu.is_open(), "a tile keeps the menu open");
            nodes.invoke_row_activated(7, 0);
            assert!(!menu.is_open(), "a choice closes it");
            assert!(!window.get_revealed(), "closing starts exit fade");
            clock.set(clock.get() + POPUP_EXIT_DURATION + Duration::from_millis(20));
            slint::platform::update_timers_and_animations();
            assert_eq!(
                events.take(),
                [
                    MenuEvent::Activated("tun".into()),
                    MenuEvent::Activated("node-5".into()),
                    MenuEvent::Closed,
                ]
            );
        }
    }
}

#[test]
fn the_scroll_bar_drags_without_choosing_a_row() {
    let clock = install_headless_platform();
    let events = Rc::new(RefCell::new(Vec::new()));
    let menu = Menu::new("Menu", WindowTheme::new(&Appearance::default()), {
        let events = events.clone();
        move |event| events.borrow_mut().push(event)
    });
    menu.show(
        nodes(),
        MenuAnchor {
            pointer: Point { x: 100, y: 100 },
            work_area: Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 700,
            },
            scale: 1.0,
        },
    )
    .unwrap();
    settle_enter(&clock);
    let window = menu.level(0);
    let (width, height) = (window.get_panel_width(), window.get_panel_height());
    Snapshot::take(window.window(), (width, height), 1.0);

    let send = |event| window.window().dispatch_event(event);
    let button = PointerEventButton::Left;
    let at = |y| LogicalPosition::new(width - 5.0, y);
    let press = |y| {
        send(WindowEvent::PointerMoved { position: at(y) });
        send(WindowEvent::PointerPressed {
            position: at(y),
            button,
        });
    };
    let drag = |y| send(WindowEvent::PointerMoved { position: at(y) });
    let release = |y| {
        send(WindowEvent::PointerReleased {
            position: at(y),
            button,
        });
    };
    let list_top = 6.0 + window.get_fixed_height();
    let list_height = height - 6.0 - list_top;
    let end = list_height - 60.0 * 36.0;
    let assert_scroll = |expected: f32| {
        let scroll = window.get_scroll_y();
        assert!((scroll - expected).abs() < 1.0, "{scroll} != {expected}");
    };

    // The thumb follows the pointer to both ends, and stops there.
    window.set_scroll_y(0.0);
    press(list_top + 10.0);
    assert_scroll(0.0);
    drag(height + 50.0);
    assert_scroll(end);
    drag(list_top - 50.0);
    assert_scroll(0.0);
    release(list_top - 50.0);

    // A press beside the thumb brings its middle to the pointer.
    let middle = list_top + list_height / 2.0;
    press(middle);
    assert_scroll(end / 2.0);
    release(middle);

    // The wheel scrolls the list over the bar too.
    send(WindowEvent::PointerScrolled {
        position: at(middle),
        delta_x: 0.0,
        delta_y: 36.0,
    });
    assert_scroll(end / 2.0 + 36.0);

    assert!(menu.is_open());
    assert_eq!(events.take(), []);
}
