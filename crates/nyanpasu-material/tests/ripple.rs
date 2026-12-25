//! Presses a button of the gallery and watches the ripple, without an OS
//! window. One test: the Slint platform is per process.

use std::{cell::Cell, time::Duration};

use nyanpasu_material::{
    Appearance, AppearanceMode, Gallery, WindowTheme,
    testing::{Snapshot, install_headless_platform},
};
use slint::{
    LogicalPosition,
    platform::{PointerEventButton, WindowEvent},
};

/// The bounds of the first button, "Filled".
const LEFT: f32 = 24.0;
const TOP: f32 = 24.0;
const HEIGHT: f32 = 40.0;
const TOUCH: LogicalPosition = LogicalPosition::new(LEFT + 20.0, TOP + 20.0);
const BUTTON: PointerEventButton = PointerEventButton::Left;

fn advance(clock: &Cell<Duration>, millis: u64) {
    clock.set(clock.get() + Duration::from_millis(millis));
    slint::platform::update_timers_and_animations();
}

#[test]
fn a_press_ripples_until_it_is_released() {
    let clock = install_headless_platform();
    for (mode, name) in [
        (AppearanceMode::Light, "light"),
        (AppearanceMode::Dark, "dark"),
    ] {
        let gallery = Gallery::new(&WindowTheme::new(&Appearance {
            mode,
            ..Default::default()
        }))
        .unwrap();
        let shot = || Snapshot::take(gallery.window(), (560.0, 88.0), 2.0);
        // Pixels of the button apart from its corners, whose radius animates.
        let button = |shot: &Snapshot| {
            (0..HEIGHT as usize)
                .flat_map(|y| (24..60).map(move |x| (x as f32, y as f32)))
                .map(|(x, y)| shot.at(LEFT + x, TOP + y))
                .collect::<Vec<_>>()
        };
        let send = |event| gallery.window().dispatch_event(event);
        let press = || {
            send(WindowEvent::PointerPressed {
                position: TOUCH,
                button: BUTTON,
            });
        };
        let release = || {
            send(WindowEvent::PointerReleased {
                position: TOUCH,
                button: BUTTON,
            });
        };

        shot();
        send(WindowEvent::PointerMoved { position: TOUCH });
        advance(&clock, 1000);
        shot();
        advance(&clock, 1000);
        let resting = button(&shot());

        // Twice, because the second press starts from an empty surface again.
        for _ in 0..2 {
            press();
            shot();
            advance(&clock, 225);
            let spreading = shot();
            spreading.save(&format!("ripple-spreading-{name}"));
            assert_ne!(button(&spreading), resting);
            advance(&clock, 225);
            let held = shot();
            held.save(&format!("ripple-held-{name}"));
            advance(&clock, 5000);
            assert_eq!(button(&shot()), button(&held), "it holds");
            assert_ne!(button(&held), resting);
            release();
            shot();
            advance(&clock, 500);
            assert_eq!(button(&shot()), resting, "it is gone");
        }

        // A tap shorter than a frame shows the whole wave.
        press();
        release();
        shot();
        advance(&clock, 225);
        assert_ne!(button(&shot()), resting);
        advance(&clock, 225);
        shot();
        advance(&clock, 150);
        assert_ne!(button(&shot()), resting);
        advance(&clock, 500);
        assert_eq!(button(&shot()), resting);
        assert!(!gallery.window().has_active_animations());

        let tap = || {
            press();
            release();
            shot();
        };
        // A tap leaves the wave before it as it is, and adds its own.
        tap();
        advance(&clock, 300);
        let one = button(&shot());
        tap();
        assert_eq!(button(&shot()), one, "the first wave goes on");
        advance(&clock, 150);
        let two = shot();
        two.save(&format!("ripple-stacked-{name}"));
        advance(&clock, 1000);
        shot();
        advance(&clock, 1000);
        assert_eq!(button(&shot()), resting);
        tap();
        advance(&clock, 450);
        assert_ne!(button(&two), button(&shot()), "both waves show");
        advance(&clock, 1000);
        shot();

        // There is no limit to how many run at once.
        let strength = |shot: &Snapshot| {
            button(shot)
                .iter()
                .zip(&resting)
                .map(|(pixel, resting)| {
                    u32::from(pixel.r.abs_diff(resting.r))
                        + u32::from(pixel.g.abs_diff(resting.g))
                        + u32::from(pixel.b.abs_diff(resting.b))
                })
                .sum::<u32>()
        };
        let mut strongest = 0;
        for _ in 0..40 {
            tap();
            advance(&clock, 10);
            strongest = strongest.max(strength(&shot()));
        }
        assert!(strongest > 3 * strength(&two), "forty taps outweigh two");
        for _ in 0..4 {
            advance(&clock, 500);
            shot();
        }
        assert_eq!(button(&shot()), resting, "all of them are gone");
        assert!(!gallery.window().has_active_animations());
    }
}
