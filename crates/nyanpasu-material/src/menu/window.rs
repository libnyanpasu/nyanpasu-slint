use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

use i_slint_backend_winit::{EventResult, WinitWindowAccessor as _, winit::event::WindowEvent};
use slint::{
    ComponentHandle as _, Model as _, ModelRc, PlatformError, SharedString, Timer, TimerMode,
    VecModel,
};

use super::{
    cascade::{Input, Key, Spot},
    model::{ChoiceDetail, DetailTone, EntryId, MenuItem, MenuPage, TileAccent},
    session::{MenuAnchor, MenuSession, Outcome},
};
use crate::{
    WindowTheme, apply_glass, apply_theme,
    motion::{MENU_SLIDE_DISTANCE, RevealDirection, WindowPresence},
    placement::{Point, Rect, root_reveal_direction, submenu_reveal_direction},
    platform::{WindowRole, activate, apply_window_glass, with_window_role},
    ui,
};

/// Preferred corner radius of a menu panel in logical pixels.
const MENU_CORNER_RADIUS: f32 = 20.0;
/// How long after a level lost the focus another one may take it before the
/// menu counts as left. Moving the focus between two windows is two events,
/// which X11 can deliver apart.
const FOCUS_GRACE: Duration = Duration::from_millis(50);
/// How long the pointer stays away from a menu that never got the focus, and so
/// cannot notice a click elsewhere, before it closes.
const UNFOCUSED_LINGER: Duration = Duration::from_secs(2);
/// How far back the pointer's direction is measured. A single move is too
/// short to tell where it goes.
const AIM_SPAN: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuEvent {
    /// The user chose the entry. The menu closes by itself if the entry says
    /// so, with [`Self::Closed`] following.
    Activated(EntryId),
    /// The menu was open and no longer is.
    Closed,
}

/// A menu and its windows. The windows are created on first use and kept
/// hidden between uses. It belongs to the event loop's thread.
pub struct Menu {
    inner: Rc<Inner>,
}

/// Double-buffered slot for a single menu depth so switching between sibling
/// submenus can fade out the retiring panel while sliding in the next one.
#[derive(Clone)]
struct LevelSlot {
    active: Rc<LevelWindow>,
    standby: Option<Rc<LevelWindow>>,
}

impl LevelSlot {
    fn for_each(&self, mut f: impl FnMut(&Rc<LevelWindow>)) {
        f(&self.active);
        if let Some(standby) = &self.standby {
            f(standby);
        }
    }

    fn any(&self, mut f: impl FnMut(&Rc<LevelWindow>) -> bool) -> bool {
        f(&self.active) || self.standby.as_ref().is_some_and(f)
    }
}

struct Inner {
    title: SharedString,
    theme: RefCell<WindowTheme>,
    session: RefCell<Option<MenuSession>>,
    windows: RefCell<Vec<LevelSlot>>,
    /// Where the pointer was lately, oldest first.
    trail: RefCell<VecDeque<(Instant, Point)>>,
    timer: Timer,
    focus_timer: Timer,
    /// Whether the open menu had the focus at least once. Windows can report
    /// a window as unfocused before it gets the focus.
    had_focus: Cell<bool>,
    on_event: Box<dyn Fn(MenuEvent)>,
}

struct LevelWindow {
    window: ui::MenuWindow,
    fixed: Rc<VecModel<ui::MenuRow>>,
    scroll: Rc<VecModel<ui::MenuRow>>,
    /// What the models were filled from, to leave unchanged rows alone.
    page: RefCell<Rc<MenuPage>>,
    /// The `MenuSession` level id currently displayed in this window.
    level_id: Cell<Option<u64>>,
    /// Where it is and the scale of its size, as last asked for.
    place: Cell<Option<(Rect, f32)>>,
    /// Whether it takes the focus once winit has created its window.
    takes_focus: Cell<bool>,
    /// Whether it was put back where it belongs since it was shown.
    put_back: Cell<bool>,
    /// Whether native OS glass has been configured for the current show cycle.
    glass_applied: Cell<bool>,
    /// Presence animation lifecycle for enter/exit transitions.
    presence: Cell<WindowPresence>,
    reveal_timer: Timer,
    exit_timer: Timer,
    shown: Cell<bool>,
    focused: Cell<bool>,
}

impl Menu {
    /// `title` names its windows to the window manager; nothing shows it.
    /// `on_event` runs on the event loop's thread and may call back into the
    /// menu.
    pub fn new(
        title: impl Into<SharedString>,
        theme: WindowTheme,
        on_event: impl Fn(MenuEvent) + 'static,
    ) -> Self {
        Self {
            inner: Rc::new(Inner {
                title: title.into(),
                theme: RefCell::new(theme),
                session: RefCell::default(),
                windows: RefCell::default(),
                trail: RefCell::default(),
                timer: Timer::default(),
                focus_timer: Timer::default(),
                had_focus: Cell::new(false),
                on_event: Box::new(on_event),
            }),
        }
    }

    pub fn set_theme(&self, theme: WindowTheme) {
        for slot in self.inner.windows.borrow().iter() {
            slot.for_each(|level| {
                apply_theme!(&level.window, ui, &theme);
                if level.shown.get() {
                    level.apply_glass();
                }
            });
        }
        self.inner.theme.replace(theme);
    }

    /// Opens `page` at `anchor`, replacing a menu that is open.
    pub fn show(&self, page: MenuPage, anchor: MenuAnchor) -> Result<(), PlatformError> {
        self.inner.timer.stop();
        self.inner.focus_timer.stop();
        self.inner.had_focus.set(
            self.inner
                .windows
                .borrow()
                .iter()
                .any(|slot| slot.any(|level| level.shown.get() && level.focused.get())),
        );
        self.inner.trail.borrow_mut().clear();
        self.inner
            .session
            .replace(Some(MenuSession::new(page, anchor)));
        // A level left open by the menu before moves on its own.
        self.inner.sync()?;
        if let Some(root) = self.inner.windows.borrow().first() {
            root.active.focus();
        }
        Ok(())
    }

    /// Shows a new version of the open menu and keeps the open submenus that
    /// are still in it. Does nothing while the menu is closed.
    pub fn update(&self, page: MenuPage) -> Result<(), PlatformError> {
        {
            let mut session = self.inner.session.borrow_mut();
            let Some(session) = session.as_mut() else {
                return Ok(());
            };
            self.inner.read_scroll(session);
            session.update(page);
        }
        self.inner.sync()
    }

    pub fn close(&self) {
        self.inner.close();
    }

    pub fn is_open(&self) -> bool {
        self.inner.session.borrow().is_some()
    }

    #[cfg(all(test, feature = "testing"))]
    pub(super) fn level(&self, level: usize) -> ui::MenuWindow {
        self.inner.windows.borrow()[level]
            .active
            .window
            .clone_strong()
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        self.inner.hide_now_from(0);
    }
}

impl Inner {
    fn close(&self) {
        if self.session.take().is_none() {
            return;
        }
        self.timer.stop();
        self.focus_timer.stop();
        self.begin_hide_from(0);
        (self.on_event)(MenuEvent::Closed);
    }

    fn begin_hide_from(&self, level: usize) {
        // The deepest first, so that the focus never falls back to a level
        // that closes too.
        for slot in self.windows.borrow().iter().skip(level).rev() {
            slot.for_each(|window| window.begin_hide());
        }
    }

    fn hide_now_from(&self, level: usize) {
        for slot in self.windows.borrow().iter().skip(level).rev() {
            slot.for_each(|window| window.hide_now());
        }
    }

    fn read_scroll(&self, session: &mut MenuSession) {
        for (index, slot) in self
            .windows
            .borrow()
            .iter()
            .enumerate()
            .take(session.depth())
        {
            session.set_scrolled(index, -slot.active.window.get_scroll_y());
        }
    }

    fn handle(self: &Rc<Self>, input: Input) {
        let outcomes = {
            let mut session = self.session.borrow_mut();
            let Some(session) = session.as_mut() else {
                return;
            };
            self.read_scroll(session);
            session.handle(input)
        };
        if let Err(error) = self.sync() {
            // The levels that could be shown still work.
            eprintln!("Failed to show a menu level: {error}");
        }
        for outcome in outcomes {
            match outcome {
                Outcome::Activated(id) => (self.on_event)(MenuEvent::Activated(id)),
                Outcome::CloseMenu => self.close(),
                Outcome::StartTimer(delay) => {
                    let inner = Rc::downgrade(self);
                    self.timer.start(TimerMode::SingleShot, delay, move || {
                        if let Some(inner) = inner.upgrade() {
                            inner.handle(Input::TimerElapsed);
                        }
                    });
                }
                Outcome::StopTimer => self.timer.stop(),
            }
        }
    }

    fn hovered(self: &Rc<Self>, level: usize, spot: Spot) {
        let (from, to) = {
            let trail = self.trail.borrow();
            match (trail.front(), trail.back()) {
                (Some((_, from)), Some((_, to))) => (*from, *to),
                _ => return self.handle(still(level, spot)),
            }
        };
        self.handle(Input::Hover {
            level,
            spot,
            from,
            to,
        });
    }

    fn pointer_moved(self: &Rc<Self>, level: usize, x: f64, y: f64) {
        let Some(origin) = self
            .session
            .borrow()
            .as_ref()
            .filter(|session| level < session.depth())
            .map(|session| session.rect(level))
        else {
            return;
        };
        if !self.had_focus.get() {
            self.focus_timer.stop();
        }
        let (has_left_row, is_keyboard) = {
            let mut session = self.session.borrow_mut();
            let session = session.as_mut().expect("the menu is open, as seen above");
            self.read_scroll(session);
            let y = y as f32 / session.scale();
            (session.has_left_row(level, y), session.is_keyboard())
        };
        if has_left_row {
            self.handle(Input::PointerLeft);
        }
        let now = Instant::now();
        let mut trail = self.trail.borrow_mut();
        while trail
            .front()
            .is_some_and(|(at, _)| now.duration_since(*at) > AIM_SPAN)
        {
            trail.pop_front();
        }
        trail.push_back((
            now,
            Point {
                x: origin.x + x as i32,
                y: origin.y + y as i32,
            },
        ));
        drop(trail);
        // Only the highlight of the keyboard reacts to it, and the pointer
        // moves often.
        if is_keyboard {
            self.handle(Input::PointerMoved);
        }
    }

    fn focus_changed(self: &Rc<Self>, level: &LevelWindow, focused: bool) {
        if !level.presence.get().is_active() {
            level.focused.set(false);
            return;
        }
        level.focused.set(focused);
        if focused {
            self.had_focus.set(true);
            self.focus_timer.stop();
        } else if self.had_focus.get() {
            self.close_unless_focused(FOCUS_GRACE);
        }
    }

    fn pointer_left(self: &Rc<Self>) {
        self.handle(Input::PointerLeft);
        if !self.had_focus.get() {
            self.close_unless_focused(UNFOCUSED_LINGER);
        }
    }

    fn close_unless_focused(self: &Rc<Self>, delay: Duration) {
        let inner = Rc::downgrade(self);
        self.focus_timer
            .start(TimerMode::SingleShot, delay, move || {
                let Some(inner) = inner.upgrade() else {
                    return;
                };
                let focused = inner.windows.borrow().iter().any(|slot| {
                    slot.any(|level| {
                        level.shown.get() && level.presence.get().is_active() && level.focused.get()
                    })
                });
                if !focused {
                    inner.close();
                }
            });
    }

    /// Makes the windows show the session.
    fn sync(self: &Rc<Self>) -> Result<(), PlatformError> {
        let depth = self.session.borrow().as_ref().map_or(0, MenuSession::depth);
        while self.windows.borrow().len() < depth {
            let index = self.windows.borrow().len();
            let level = self.create_window(index)?;
            self.windows.borrow_mut().push(LevelSlot {
                active: level,
                standby: None,
            });
        }

        // The focus goes back to the parent before its submenu disappears;
        // otherwise the system may hand it to another application.
        let loses_focus = self
            .windows
            .borrow()
            .iter()
            .skip(depth)
            .any(|slot| slot.any(|level| level.shown.get() && level.focused.get()));
        if loses_focus
            && let Some(parent) = depth
                .checked_sub(1)
                .and_then(|last| self.windows.borrow().get(last).map(|s| s.active.clone()))
        {
            parent.focus();
        }
        self.begin_hide_from(depth);

        for index in 0..depth {
            // Setting properties can run Slint callbacks, so the session is
            // only borrowed to read it.
            let (view, page) = {
                let session = self.session.borrow();
                let Some(session) = session.as_ref() else {
                    return Ok(());
                };
                let rect = session.rect(index);
                let direction = if index == 0 {
                    root_reveal_direction(session.anchor_pointer(), rect)
                } else {
                    submenu_reveal_direction(session.rect(index - 1), rect)
                };
                (
                    LevelView {
                        level_id: session.level_id(index),
                        rect,
                        scale: session.scale(),
                        scrolled: session.scrolled(index),
                        highlight: session.highlight(index),
                        keyboard: session.is_keyboard(),
                        direction,
                    },
                    session.page(index).clone(),
                )
            };

            // When switching to a different sibling submenu at `index >= 1`,
            // swap in the standby window so the previous submenu can fade out
            // cleanly while the new one slides in. In-place updates preserve
            // `level_id`, so height changes do not trigger a swap.
            let should_swap = {
                let slots = self.windows.borrow();
                let active = &slots[index].active;
                index > 0
                    && active.presence.get().is_active()
                    && active
                        .level_id
                        .get()
                        .is_some_and(|prev_id| prev_id != view.level_id)
            };
            if should_swap {
                let needs_standby = self.windows.borrow()[index].standby.is_none();
                if needs_standby {
                    let standby = self.create_window(index)?;
                    self.windows.borrow_mut()[index].standby = Some(standby);
                }
                let retiring = {
                    let mut slots = self.windows.borrow_mut();
                    let slot = &mut slots[index];
                    let standby = slot.standby.take().expect("standby created above");
                    let retiring = std::mem::replace(&mut slot.active, standby);
                    slot.standby = Some(retiring.clone());
                    retiring
                };
                retiring.begin_hide();
            }

            let level = self.windows.borrow()[index].active.clone();
            level.fill(&page);
            level.show(view)?;
        }
        Ok(())
    }

    fn create_window(self: &Rc<Self>, index: usize) -> Result<Rc<LevelWindow>, PlatformError> {
        let window = with_window_role(WindowRole::Menu, || {
            let window = ui::MenuWindow::new()?;
            window.set_window_title(self.title.clone());
            window.window();
            Ok::<_, PlatformError>(window)
        })?;
        apply_theme!(&window, ui, &self.theme.borrow());
        let level = Rc::new(LevelWindow {
            fixed: Rc::default(),
            scroll: Rc::default(),
            page: RefCell::default(),
            level_id: Cell::new(None),
            place: Cell::new(None),
            takes_focus: Cell::new(false),
            put_back: Cell::new(false),
            glass_applied: Cell::new(false),
            presence: Cell::new(WindowPresence::new()),
            reveal_timer: Timer::default(),
            exit_timer: Timer::default(),
            shown: Cell::new(false),
            focused: Cell::new(false),
            window,
        });
        level
            .window
            .set_fixed_rows(ModelRc::from(level.fixed.clone()));
        level
            .window
            .set_scroll_rows(ModelRc::from(level.scroll.clone()));

        let inner = Rc::downgrade(self);
        let weak_level = Rc::downgrade(&level);
        level.window.on_row_hovered({
            let inner = inner.clone();
            let weak_level = weak_level.clone();
            move |row, cell| {
                if weak_level
                    .upgrade()
                    .is_some_and(|l| l.presence.get().is_active())
                {
                    with_spot(&inner, row, cell, |inner, spot| inner.hovered(index, spot));
                }
            }
        });
        level.window.on_row_activated({
            let inner = inner.clone();
            let weak_level = weak_level.clone();
            move |row, cell| {
                if weak_level
                    .upgrade()
                    .is_some_and(|l| l.presence.get().is_active())
                {
                    with_spot(&inner, row, cell, |inner, spot| {
                        inner.handle(Input::Click { level: index, spot });
                    });
                }
            }
        });
        level.window.on_key({
            let inner = inner.clone();
            let weak_level = weak_level.clone();
            move |text| {
                let (Some(inner), Some(level), Some(key)) =
                    (inner.upgrade(), weak_level.upgrade(), key(&text))
                else {
                    return false;
                };
                if !level.presence.get().is_active() {
                    return false;
                }
                inner.handle(Input::Key(key));
                true
            }
        });
        level
            .window
            .window()
            .on_winit_window_event(move |_, event| {
                if let (Some(inner), Some(level)) = (inner.upgrade(), weak_level.upgrade()) {
                    level.settle(event);
                    match event {
                        WindowEvent::Focused(focused) => inner.focus_changed(&level, *focused),
                        WindowEvent::CursorMoved { position, .. }
                            if level.presence.get().is_active() =>
                        {
                            inner.pointer_moved(index, position.x, position.y);
                        }
                        WindowEvent::CursorLeft { .. } if level.presence.get().is_active() => {
                            inner.pointer_left();
                        }
                        _ => {}
                    }
                }
                EventResult::Propagate
            });
        Ok(level)
    }
}

struct LevelView {
    level_id: u64,
    rect: Rect,
    scale: f32,
    scrolled: f32,
    highlight: Option<Spot>,
    keyboard: bool,
    direction: RevealDirection,
}

impl LevelWindow {
    /// Updates the rows that changed. Replacing them all would end a press
    /// that is on one.
    fn fill(&self, page: &Rc<MenuPage>) {
        // A page holds the pages of all its submenus, which take long to
        // compare.
        if Rc::ptr_eq(&self.page.borrow(), page) {
            return;
        }
        let previous = self.page.replace(page.clone());
        self.window.set_fixed_height(page.fixed_height());
        update_rows(&self.fixed, &previous.fixed, &page.fixed);
        update_rows(&self.scroll, &previous.scroll, &page.scroll);
    }

    fn show(self: &Rc<Self>, view: LevelView) -> Result<(), PlatformError> {
        let window = &self.window;
        let (width, height) = (
            view.rect.width as f32 / view.scale,
            view.rect.height as f32 / view.scale,
        );
        window.set_panel_width(width);
        window.set_panel_height(height);
        window.set_highlighted_row(index(view.highlight.map(|spot| spot.row)));
        window.set_highlighted_cell(index(view.highlight.map(|spot| spot.cell)));
        window.set_keyboard(view.keyboard);
        window.set_scroll_y(-view.scrolled);

        self.level_id.set(Some(view.level_id));
        if self.place.replace(Some((view.rect, view.scale))) != Some((view.rect, view.scale)) {
            window
                .window()
                .set_position(slint::PhysicalPosition::new(view.rect.x, view.rect.y));
            window
                .window()
                .set_size(slint::LogicalSize::new(width, height));
        }

        if !self.presence.get().is_active() {
            self.exit_timer.stop();
            self.reveal_timer.stop();
            let mut presence = self.presence.get();
            let generation = presence.begin_enter();
            self.presence.set(presence);

            let (dx, dy) = view.direction.slide_offset(MENU_SLIDE_DISTANCE);
            window.set_enter_x(dx);
            window.set_enter_y(dy);
            window.set_revealed(false);

            if !self.shown.get() {
                self.put_back.set(false);
                self.glass_applied.set(false);
                window.show()?;
                self.shown.set(true);
                window.invoke_take_focus();
            }
            self.apply_glass();

            let weak = Rc::downgrade(self);
            self.reveal_timer
                .start(TimerMode::SingleShot, Duration::ZERO, move || {
                    let Some(level) = weak.upgrade() else {
                        return;
                    };
                    let mut presence = level.presence.get();
                    if presence.mark_visible(generation) {
                        level.presence.set(presence);
                        level.window.set_revealed(true);
                    }
                });
        }
        Ok(())
    }

    fn apply_glass(&self) {
        let dark = self.window.global::<ui::Theme>().get_is_dark();
        if let Some(outcome) = self
            .window
            .window()
            .with_winit_window(|window| apply_window_glass(window, dark, MENU_CORNER_RADIUS))
        {
            self.glass_applied.set(true);
            apply_glass!(&self.window, ui, outcome);
        }
    }

    /// Finishes showing the window: Slint has winit create it only after
    /// `show`, and its first event is the earliest sign of it.
    fn settle(&self, event: &WindowEvent) {
        if !self.shown.get() {
            return;
        }
        if !self.glass_applied.get() {
            self.apply_glass();
        }
        if self.takes_focus.take() {
            self.focus();
        }
        // Some X11 window managers only place a window that is mapped.
        if let (WindowEvent::Moved(position), Some((rect, _))) = (event, self.place.get())
            && (position.x, position.y) != (rect.x, rect.y)
            && !self.put_back.replace(true)
        {
            self.window
                .window()
                .set_position(slint::PhysicalPosition::new(rect.x, rect.y));
        }
    }

    fn begin_hide(self: &Rc<Self>) {
        self.reveal_timer.stop();
        let reduced_motion = self.window.global::<ui::Theme>().get_reduced_motion();
        let mut presence = self.presence.get();
        let Some((generation, delay)) = presence.begin_exit(reduced_motion) else {
            return;
        };
        self.presence.set(presence);
        self.focused.set(false);
        self.takes_focus.set(false);

        if delay.is_zero() {
            self.hide_now();
            return;
        }

        self.window.set_revealed(false);
        let weak = Rc::downgrade(self);
        self.exit_timer
            .start(TimerMode::SingleShot, delay, move || {
                let Some(level) = weak.upgrade() else {
                    return;
                };
                let mut presence = level.presence.get();
                if presence.finish_exit(generation) {
                    level.presence.set(presence);
                    level.hide_now();
                }
            });
    }

    fn hide_now(&self) {
        self.reveal_timer.stop();
        self.exit_timer.stop();
        let mut presence = self.presence.get();
        presence.force_hidden();
        self.presence.set(presence);
        self.window.set_revealed(false);
        if self.shown.replace(false) {
            self.focused.set(false);
            self.takes_focus.set(false);
            self.level_id.set(None);
            self.place.set(None);
            self.glass_applied.set(false);
            if let Err(error) = self.window.hide() {
                eprintln!("Failed to hide a menu level: {error}");
            }
        }
    }

    fn focus(&self) {
        let activated = self.window.window().with_winit_window(activate);
        self.takes_focus.set(activated.is_none());
    }
}

/// A hover without a known movement.
fn still(level: usize, spot: Spot) -> Input {
    let point = Point { x: 0, y: 0 };
    Input::Hover {
        level,
        spot,
        from: point,
        to: point,
    }
}

fn with_spot(inner: &Weak<Inner>, row: i32, cell: i32, act: impl FnOnce(&Rc<Inner>, Spot)) {
    if let (Some(inner), Ok(row), Ok(cell)) =
        (inner.upgrade(), usize::try_from(row), usize::try_from(cell))
    {
        act(&inner, Spot { row, cell });
    }
}

/// A row or cell number as Slint takes it, -1 for none.
fn index(position: Option<usize>) -> i32 {
    position
        .and_then(|position| i32::try_from(position).ok())
        .unwrap_or(-1)
}

fn key(text: &str) -> Option<Key> {
    let is = |key: slint::platform::Key| text == slint::SharedString::from(key).as_str();
    use slint::platform::Key as Slint;
    if is(Slint::UpArrow) {
        Some(Key::Up)
    } else if is(Slint::DownArrow) {
        Some(Key::Down)
    } else if is(Slint::LeftArrow) {
        Some(Key::Left)
    } else if is(Slint::RightArrow) {
        Some(Key::Right)
    } else if is(Slint::Return) || text == " " {
        Some(Key::Enter)
    } else if is(Slint::Escape) {
        Some(Key::Escape)
    } else {
        None
    }
}

fn update_rows(model: &VecModel<ui::MenuRow>, previous: &[MenuItem], next: &[MenuItem]) {
    if previous.len() != next.len() || model.row_count() != next.len() {
        model.set_vec(next.iter().map(menu_row).collect::<Vec<_>>());
        return;
    }
    for (index, (previous, next)) in previous.iter().zip(next).enumerate() {
        if previous != next {
            model.set_row_data(index, menu_row(next));
        }
    }
}

fn menu_row(item: &MenuItem) -> ui::MenuRow {
    let row = ui::MenuRow {
        height: item.height(),
        enabled: true,
        selected: -1,
        ..Default::default()
    };
    match item {
        MenuItem::Separator => ui::MenuRow {
            kind: ui::MenuRowKind::Separator,
            ..row
        },
        MenuItem::Note(text) => ui::MenuRow {
            kind: ui::MenuRowKind::Note,
            label: text.into(),
            ..row
        },
        MenuItem::Error(text) => ui::MenuRow {
            kind: ui::MenuRowKind::Error,
            label: text.into(),
            ..row
        },
        MenuItem::Tiles(tiles) => ui::MenuRow {
            kind: ui::MenuRowKind::Tiles,
            cells: tiles
                .iter()
                .map(|tile| ui::MenuCell {
                    label: tile.label.as_str().into(),
                    detail: tile.detail.as_str().into(),
                    icon: tile.icon.into(),
                    checked: tile.checked,
                    enabled: tile.enabled,
                    accent: match tile.accent {
                        TileAccent::Primary => ui::Accent::Primary,
                        TileAccent::Tertiary => ui::Accent::Tertiary,
                    },
                })
                .collect::<Vec<_>>()
                .as_slice()
                .into(),
            ..row
        },
        MenuItem::Segments(segments) => ui::MenuRow {
            kind: ui::MenuRowKind::Segments,
            options: segments
                .iter()
                .map(|segment| segment.label.as_str().into())
                .collect::<Vec<slint::SharedString>>()
                .as_slice()
                .into(),
            selected: index(segments.iter().position(|segment| segment.selected)),
            ..row
        },
        MenuItem::Action {
            label,
            icon,
            enabled,
            ..
        } => ui::MenuRow {
            kind: ui::MenuRowKind::Action,
            label: label.into(),
            icon: (*icon).into(),
            enabled: *enabled,
            ..row
        },
        MenuItem::Toggle {
            label,
            icon,
            checked,
            enabled,
            ..
        } => ui::MenuRow {
            kind: ui::MenuRowKind::Toggle,
            label: label.into(),
            icon: (*icon).into(),
            checked: *checked,
            enabled: *enabled,
            ..row
        },
        MenuItem::Choice {
            label,
            selected,
            pinned,
            detail,
            enabled,
            ..
        } => {
            let (value, value_icon, tone) = match detail {
                ChoiceDetail::None => (Default::default(), ui::IconName::None, DetailTone::Muted),
                ChoiceDetail::Unknown => {
                    (Default::default(), ui::IconName::Bolt, DetailTone::Muted)
                }
                ChoiceDetail::Text { text, tone } => (text.into(), ui::IconName::None, *tone),
            };
            ui::MenuRow {
                kind: ui::MenuRowKind::Choice,
                label: label.into(),
                checked: *selected,
                pinned: *pinned,
                enabled: *enabled,
                value,
                value_icon,
                tone: match tone {
                    DetailTone::Muted => ui::MenuTone::Muted,
                    DetailTone::Good => ui::MenuTone::Good,
                    DetailTone::Slow => ui::MenuTone::Slow,
                    DetailTone::Bad => ui::MenuTone::Bad,
                },
                ..row
            }
        }
        MenuItem::Submenu {
            label,
            icon,
            value,
            pinned,
            ..
        } => ui::MenuRow {
            kind: ui::MenuRowKind::Submenu,
            label: label.into(),
            icon: (*icon).into(),
            value: value.into(),
            pinned: *pinned,
            ..row
        },
    }
}
