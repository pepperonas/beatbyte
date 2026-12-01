//! One list renderer: the part of every "label + value" menu that
//! used to be written again per screen.
//!
//! A screen keeps what is its own — its frame, its title, what a row
//! DOES — and hands this module the rest: spawning the rows, reading
//! the cursor from keyboard, pad, guitar, wheel and pointer, painting
//! the row states, writing the values, keeping the cursor in view and
//! choosing the feedback sound. The settings screen and the pause menu
//! were two copies of all of that with small differences; now they are
//! two callers of this.
//!
//! The components are generic over a marker type `L` (one per list),
//! so two lists never answer each other's queries.

use std::marker::PhantomData;

use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::Gamepad;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::CursorMoved;

use crate::controls::{InputMap, MenuNav};
use crate::palette;
use crate::sfx::UiSound;
use crate::ui::UiFont;
use crate::ui_kit;

use super::spec::Feel;

/// A row of list `L` (index into the screen's rows); carries `Button`.
#[derive(Component)]
pub struct ListRow<L: Send + Sync + 'static>(pub usize, PhantomData<L>);

/// A row's label text — written once at spawn.
#[derive(Component)]
pub struct ListLabel<L: Send + Sync + 'static>(pub usize, PhantomData<L>);

/// A row's value text — the part that changes.
#[derive(Component)]
pub struct ListValue<L: Send + Sync + 'static>(pub usize, PhantomData<L>);

/// The scrolling panel that holds list `L`'s rows.
#[derive(Component)]
pub struct ListPanel<L: Send + Sync + 'static>(PhantomData<L>);

impl<L: Send + Sync + 'static> ListPanel<L> {
    /// The marker for list `L`'s panel.
    #[must_use]
    pub fn new() -> Self {
        ListPanel(PhantomData)
    }
}

impl<L: Send + Sync + 'static> Default for ListPanel<L> {
    fn default() -> Self {
        Self::new()
    }
}

/// A row on its way in: every list's rows rise into place one after
/// another when the list is built (`docs/plans/aaa-look.md`, stage 6).
/// Removed once the row has arrived, and the row is then exactly what
/// it was built as.
#[derive(Component)]
pub struct RowEntry {
    /// The row's place in its list: what its start is delayed by.
    pub index: usize,
    /// Seconds since the row was built.
    pub age: f32,
}

impl RowEntry {
    /// A row that has just been built.
    #[must_use]
    pub fn new(index: usize) -> Self {
        RowEntry { index, age: 0.0 }
    }
}

/// How far below its place a row starts, in pixels.
pub const ENTRY_RISE: f32 = 10.0;
/// How much later each row starts than the one above it, in seconds.
pub const ENTRY_STAGGER: f32 = 0.018;
/// The last row that waits longer than the one above: a list of forty
/// rows must not take a second to arrive.
pub const ENTRY_WAVE: usize = 10;

/// How far below its place row `index` stands `age` seconds after its
/// list was built; `None` once it has arrived. The whole list is in
/// place within [`crate::motion::SLOW`]. Pure — pinned.
#[must_use]
pub fn entry_offset(index: usize, age: f32) -> Option<f32> {
    let waited = index.min(ENTRY_WAVE) as f32 * ENTRY_STAGGER;
    let t = (age - waited) / crate::motion::BASE;
    if t >= 1.0 {
        return None;
    }
    Some(ENTRY_RISE * (1.0 - crate::motion::ease(t)))
}

/// Carry every arriving row to its place. On the wall clock: the pause
/// menu's rows arrive while the song's clock stands still.
pub fn enter_rows(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut rows: Query<(Entity, &mut RowEntry, &mut Node)>,
) {
    for (entity, mut entry, mut node) in &mut rows {
        match entry_offset(entry.index, entry.age) {
            Some(below) => node.top = px(below),
            None => {
                node.top = Val::Auto;
                commands.entity(entity).remove::<RowEntry>();
            }
        }
        entry.age += time.delta_secs();
    }
}

/// How long the selection's fill takes to leave a row and to arrive on
/// the next: the cursor glides, where it used to jump.
pub const GLIDE_S: f32 = crate::motion::QUICK;

/// A row's fill on its way from `from` to `to` after `delta` seconds:
/// most of the way within [`GLIDE_S`], and exactly `to` once it is
/// close — a fill that never quite arrives is repainted for ever. A
/// `delta` of zero is no animation at all: `to`, at once. Pure —
/// pinned.
#[must_use]
pub fn glide(from: Color, to: Color, delta: f32) -> Color {
    if delta <= 0.0 {
        return to;
    }
    let (a, b) = (from.to_srgba(), to.to_srgba());
    let share = 1.0 - (-4.0 * delta / GLIDE_S).exp();
    let mixed = Srgba::new(
        a.red + (b.red - a.red) * share,
        a.green + (b.green - a.green) * share,
        a.blue + (b.blue - a.blue) * share,
        a.alpha + (b.alpha - a.alpha) * share,
    );
    let far = (mixed.red - b.red).abs()
        + (mixed.green - b.green).abs()
        + (mixed.blue - b.blue).abs()
        + (mixed.alpha - b.alpha).abs();
    if far < 0.01 { to } else { Color::Srgba(mixed) }
}

/// A row's frame — the marker, `Button` and the pointer position a
/// click steps by — for a list whose rows carry their own content (the
/// roster: a colour stripe, a name, a summary line).
pub fn row_frame<L: Send + Sync + 'static>(index: usize) -> impl Bundle {
    (
        ListRow::<L>(index, PhantomData),
        Button,
        RelativeCursorPosition::default(),
        ui_kit::row(),
    )
}

/// Spawn one row per label into `panel`. Every row carries `Button`
/// and a `RelativeCursorPosition`, so a click on its left half can
/// step down and on its right half up.
pub fn spawn_rows<'a, L: Send + Sync + 'static>(
    panel: &mut ChildSpawnerCommands,
    font: &UiFont,
    labels: impl IntoIterator<Item = &'a str>,
) {
    spawn_rows_inner::<L>(panel, font, labels, false);
}

/// Single-line rows that never shrink, for a fixed whole-row viewport.
pub fn spawn_fixed_rows<'a, L: Send + Sync + 'static>(
    panel: &mut ChildSpawnerCommands,
    font: &UiFont,
    labels: impl IntoIterator<Item = &'a str>,
) {
    spawn_rows_inner::<L>(panel, font, labels, true);
}

fn spawn_rows_inner<'a, L: Send + Sync + 'static>(
    panel: &mut ChildSpawnerCommands,
    font: &UiFont,
    labels: impl IntoIterator<Item = &'a str>,
    fixed: bool,
) {
    for (index, label) in labels.into_iter().enumerate() {
        spawn_row_at::<L>(panel, font, index, label, fixed);
    }
}

/// Spawn ONE row with an explicit index — for a list that puts other
/// things between its rows (the action menu's group headings). The
/// cursor counts rows only, so whatever sits between them is never
/// selectable.
pub fn spawn_row_at<L: Send + Sync + 'static>(
    panel: &mut ChildSpawnerCommands,
    font: &UiFont,
    index: usize,
    label: &str,
    fixed: bool,
) {
    let mut entity = panel.spawn((row_frame::<L>(index), RowEntry::new(index)));
    if fixed {
        let mut node = ui_kit::row_node();
        node.flex_shrink = 0.0;
        entity.insert(node);
    }
    entity.with_children(|row| {
        // Label and value are separate texts in a space-between
        // line. A single padded string overflowed on the
        // longest label ("TAP MODE (NO STRUM)") and hung its
        // value out of the column.
        let mut label_text = row.spawn((
            ListLabel::<L>(index, PhantomData),
            Text::new(label.to_owned()),
            font.text(ui_kit::ROW),
            TextColor(palette::TEXT_DIM),
            ui_kit::label_node(),
        ));
        if fixed {
            label_text.insert(TextLayout::default().with_no_wrap());
        }
        let mut value_text = row.spawn((
            ListValue::<L>(index, PhantomData),
            Text::new(""),
            font.text(ui_kit::ROW),
            TextColor(palette::TEXT_DIM),
            ui_kit::value_node(),
        ));
        if fixed {
            value_text.insert((
                TextLayout::default().with_no_wrap(),
                Node {
                    max_width: percent(55),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ));
        }
    });
}

/// Spawn one label-only row per label — a list of actions, like the
/// main menu, has nothing to show on the right. The label takes the
/// row's natural layout (no label node), exactly as the menu drew it.
pub fn spawn_label_rows<'a, L: Send + Sync + 'static>(
    panel: &mut ChildSpawnerCommands,
    font: &UiFont,
    labels: impl IntoIterator<Item = &'a str>,
) {
    for (index, label) in labels.into_iter().enumerate() {
        panel
            .spawn((
                ListRow::<L>(index, PhantomData),
                Button,
                ui_kit::row(),
                RowEntry::new(index),
            ))
            .with_children(|row| {
                row.spawn((
                    ListLabel::<L>(index, PhantomData),
                    Text::new(label.to_owned()),
                    font.text(ui_kit::ROW),
                    TextColor(palette::TEXT_DIM),
                ));
            });
    }
}

/// A row held in place for the screenshot harness
/// (`BEATBYTE_SHOT_ROW`): while this resource exists, every list on the
/// renderer keeps its cursor on that row whatever the devices say. The
/// pointer moves a list's cursor when it moves over a row, and a
/// window that opens under a resting mouse gets exactly that — one
/// shot in five came out on the wrong row before the row was held.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeldRow(pub usize);

/// Where a held row puts the cursor in a list of `count` rows: on the
/// row, or on the last one when the list is shorter. Pure — tested.
#[must_use]
pub fn held_row(held: Option<usize>, count: usize) -> Option<usize> {
    held.map(|row| row.min(count.saturating_sub(1)))
}

/// How many rows Page Up / Page Down move.
pub const PAGE_ROWS: usize = 8;

/// A jump key: Home, End, Page Up, Page Down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Jump {
    /// To the first row.
    Home,
    /// To the last row.
    End,
    /// [`PAGE_ROWS`] up, stopping at the first row.
    PageUp,
    /// [`PAGE_ROWS`] down, stopping at the last row.
    PageDown,
}

/// Where a jump lands in a list of `count` rows. Pure — tested.
#[must_use]
pub fn jump_to(cursor: usize, count: usize, jump: Jump) -> usize {
    let last = count.saturating_sub(1);
    match jump {
        Jump::Home => 0,
        Jump::End => last,
        Jump::PageUp => cursor.saturating_sub(PAGE_ROWS).min(last),
        Jump::PageDown => (cursor + PAGE_ROWS).min(last),
    }
}

/// What the player did to a list this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ListEvents {
    /// The navigation keys as read, for what a screen does itself
    /// (Enter on a custom row, Back).
    pub nav: MenuNavCopy,
    /// The cursor moved (keys, wheel or pointer).
    pub moved: bool,
    /// The selected row was clicked.
    pub clicked: bool,
    /// The step the input asks of the selected row, −1 or +1, if any:
    /// LEFT steps down; RIGHT and ENTER step up; a click steps down
    /// on the row's left half and up on its right half.
    pub step: Option<i32>,
    /// The right mouse button went down (a way back out).
    pub right_click: bool,
}

/// The parts of [`MenuNav`] a list screen reads, as plain data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // six independent keys
pub struct MenuNavCopy {
    /// Up.
    pub up: bool,
    /// Down.
    pub down: bool,
    /// Left.
    pub left: bool,
    /// Right.
    pub right: bool,
    /// Confirm.
    pub confirm: bool,
    /// Back.
    pub back: bool,
}

/// The step the input asks of the selected row. Pure — tested.
///
/// LEFT wins over RIGHT and ENTER pressed in the same frame: the old
/// code applied both, which nets out to nothing on a slider and to
/// two flips on a toggle, and neither was ever meant.
#[must_use]
pub fn step_of(
    left: bool,
    right: bool,
    confirm: bool,
    click_x: Option<Option<f32>>,
) -> Option<i32> {
    if left {
        Some(-1)
    } else if right || confirm {
        Some(1)
    } else {
        // A click without a position yet steps up, as a plain click
        // always did.
        click_x.map(|x| match x {
            Some(x) if x < 0.5 => -1,
            _ => 1,
        })
    }
}

/// The sound for what happened. Pure — tested.
///
/// A step speaks with the row's feel (a switch clicks, a dial ticks);
/// a cursor move without a step is the navigation blip.
#[must_use]
pub fn sound_for(stepped: Option<Feel>, moved: bool) -> Option<UiSound> {
    match stepped {
        Some(Feel::Click) => Some(UiSound::Toggle),
        Some(Feel::Tick) => Some(UiSound::Slider),
        None if moved => Some(UiSound::Navigate),
        None => None,
    }
}

/// Everything a list reads its input from.
#[derive(SystemParam)]
pub struct ListInput<'w, 's, L: Send + Sync + 'static> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    map: Res<'w, InputMap>,
    pads: Query<'w, 's, &'static Gamepad>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    wheel: MessageReader<'w, 's, MouseWheel>,
    pointer_moved: MessageReader<'w, 's, CursorMoved>,
    rows: Query<'w, 's, (&'static ListRow<L>, &'static Interaction), Changed<Interaction>>,
    positions: Query<'w, 's, (&'static ListRow<L>, &'static RelativeCursorPosition)>,
    held: Option<Res<'w, HeldRow>>,
}

impl<L: Send + Sync + 'static> ListInput<'_, '_, L> {
    /// Read this frame's input and move `cursor` over `count` rows.
    /// The cursor stops at both ends (`ui_kit::step_cursor`), the wheel
    /// scrolls rather than stepping a value (user report 2026-09-01),
    /// and the pointer selects only when it actually moved.
    pub fn read(&mut self, cursor: &mut usize, count: usize) -> ListEvents {
        self.read_inner(cursor, count, true)
    }

    /// A reordered screen resolves the screenshot's global held row itself.
    pub fn read_unheld(&mut self, cursor: &mut usize, count: usize) -> ListEvents {
        self.read_inner(cursor, count, false)
    }

    fn read_inner(&mut self, cursor: &mut usize, count: usize, hold: bool) -> ListEvents {
        let nav = if hold {
            MenuNav::read(&self.map, &self.keys, self.pads.iter())
        } else {
            MenuNav::read_without_tab(&self.map, &self.keys, self.pads.iter())
        };
        let mut moved = false;
        let mut step_cursor = |delta: i32, cursor: &mut usize| {
            *cursor = ui_kit::step_cursor(*cursor, count, delta);
            moved = true;
        };
        if nav.up {
            step_cursor(-1, cursor);
        }
        if nav.down {
            step_cursor(1, cursor);
        }
        for event in self.wheel.read() {
            if event.y > 0.0 {
                step_cursor(-1, cursor);
            } else if event.y < 0.0 {
                step_cursor(1, cursor);
            }
        }
        for (key, jump) in [
            (KeyCode::Home, Jump::Home),
            (KeyCode::End, Jump::End),
            (KeyCode::PageUp, Jump::PageUp),
            (KeyCode::PageDown, Jump::PageDown),
        ] {
            if self.keys.just_pressed(key) && count > 0 {
                let landed = jump_to(*cursor, count, jump);
                if landed != *cursor {
                    *cursor = landed;
                    moved = true;
                }
            }
        }
        let pointer = ui_kit::read_rows(self.rows.iter().map(|(row, i)| (row.0, i)));
        let pointer_moved = self.pointer_moved.read().next().is_some();
        if let Some(index) = ui_kit::hover_moves_cursor(&pointer, pointer_moved) {
            *cursor = index;
        }
        if hold && let Some(row) = held_row(self.held.as_deref().map(|held| held.0), count) {
            *cursor = row;
        }
        let click_x = pointer.clicked.then(|| {
            self.positions
                .iter()
                .find(|(row, _)| row.0 == *cursor)
                .and_then(|(_, position)| position.normalized)
                .map(|p| p.x)
        });
        ListEvents {
            nav: MenuNavCopy {
                up: nav.up,
                down: nav.down,
                left: nav.left,
                right: nav.right,
                confirm: nav.confirm,
                back: nav.back,
            },
            moved,
            clicked: pointer.clicked,
            step: step_of(nav.left, nav.right, nav.confirm, click_x),
            right_click: self.mouse.just_pressed(MouseButton::Right),
        }
    }
}

/// The queries that paint list `L`.
#[derive(SystemParam)]
pub struct ListPaint<'w, 's, L: Send + Sync + 'static> {
    /// The wall clock the selection glides on; without one (a test
    /// that builds only the rows) every state is painted at once.
    time: Option<Res<'w, Time<Real>>>,
    rows: Query<'w, 's, RowDress<L>>,
    labels: Query<'w, 's, LabelText<L>, Without<ListValue<L>>>,
    values: Query<'w, 's, ValueText<L>, Without<ListLabel<L>>>,
}

/// A row's frame: its fill, its border and whether it is shown.
type RowDress<L> = (
    &'static ListRow<L>,
    &'static mut Node,
    &'static mut BackgroundColor,
    &'static mut BorderColor,
);

/// A label's text and colour.
type LabelText<L> = (
    &'static ListLabel<L>,
    &'static mut Text,
    &'static mut TextColor,
);

/// A value's text and colour.
type ValueText<L> = (
    &'static ListValue<L>,
    &'static mut Text,
    &'static mut TextColor,
);

impl<L: Send + Sync + 'static> ListPaint<'_, '_, L> {
    /// Dress every row for `cursor` and write each value `value(index)`
    /// gives — a text is only rewritten when it changed.
    pub fn paint(&mut self, cursor: usize, high_contrast: bool, value: impl Fn(usize) -> String) {
        self.paint_full(cursor, high_contrast, usize::MAX, |index| {
            (None, value(index))
        });
    }

    /// [`Self::paint`] for a list whose length changes (the about
    /// screen's changelog opens and closes): only the first `shown`
    /// rows are displayed, and `text(index)` gives the value and, where
    /// it is not the one spawned, the label.
    pub fn paint_full(
        &mut self,
        cursor: usize,
        high_contrast: bool,
        shown: usize,
        text: impl Fn(usize) -> (Option<String>, String),
    ) {
        self.paint_armed(cursor, None, high_contrast, shown, text);
    }

    /// [`Self::paint_full`] with one row drawn ARMED — waiting for the
    /// player (the controls screen while it captures a binding).
    pub fn paint_armed(
        &mut self,
        cursor: usize,
        armed: Option<usize>,
        high_contrast: bool,
        shown: usize,
        text: impl Fn(usize) -> (Option<String>, String),
    ) {
        self.paint_range(cursor, armed, high_contrast, 0..shown, text);
    }

    /// Paint only a fixed window of rows; hidden rows occupy no layout space.
    pub fn paint_window(
        &mut self,
        cursor: usize,
        high_contrast: bool,
        visible: std::ops::Range<usize>,
        value: impl Fn(usize) -> String,
    ) {
        self.paint_range(cursor, None, high_contrast, visible, |index| {
            (None, value(index))
        });
    }

    /// A reordered window supplies labels and values for its visible slots.
    pub fn paint_window_full(
        &mut self,
        cursor: usize,
        high_contrast: bool,
        visible: std::ops::Range<usize>,
        text: impl Fn(usize) -> (Option<String>, String),
    ) {
        self.paint_range(cursor, None, high_contrast, visible, text);
    }

    fn paint_range(
        &mut self,
        cursor: usize,
        armed: Option<usize>,
        high_contrast: bool,
        shown: std::ops::Range<usize>,
        text: impl Fn(usize) -> (Option<String>, String),
    ) {
        let style = |index: usize| {
            ui_kit::styled_row(
                ui_kit::state_for(index == cursor, armed == Some(index)),
                high_contrast,
            )
        };
        let delta = self.time.as_ref().map_or(0.0, |time| time.delta_secs());
        for (row, mut node, mut background, mut border) in &mut self.rows {
            let display = if shown.contains(&row.0) {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != display {
                node.display = display;
            }
            if !shown.contains(&row.0) {
                continue;
            }
            let style = style(row.0);
            if background.0 != style.background {
                background.0 = glide(background.0, style.background, delta);
            }
            let accent_border = BorderColor::all(style.accent);
            if *border != accent_border {
                *border = accent_border;
            }
        }
        for (label, mut words, mut color) in &mut self.labels {
            if shown.contains(&label.0)
                && let (Some(wanted), _) = text(label.0)
                && words.0 != wanted
            {
                wanted.clone_into(&mut words.0);
            }
            let wanted_color = style(label.0).label;
            if color.0 != wanted_color {
                color.0 = wanted_color;
            }
        }
        for (slot, mut words, mut color) in &mut self.values {
            if shown.contains(&slot.0) {
                let (_, wanted) = text(slot.0);
                if words.0 != wanted {
                    wanted.clone_into(&mut words.0);
                }
            }
            let wanted_color = style(slot.0).value;
            if color.0 != wanted_color {
                color.0 = wanted_color;
            }
        }
    }
}

/// Keep the cursor row in view: the measured whole-row window the
/// browser and the controls screen use.
pub fn follow_cursor<L: Send + Sync + 'static>(
    cursor: usize,
    count: usize,
    rows: &Query<(&ListRow<L>, &ComputedNode)>,
    lists: &mut Query<(&mut ScrollPosition, &mut Node), With<ListPanel<L>>>,
) {
    let Ok((mut scroll, mut node)) = lists.single_mut() else {
        return;
    };
    let Some(row) = rows
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.size().y > 0.0)
    else {
        return;
    };
    ui_kit::follow_list(cursor, count, row, &mut scroll, &mut node);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_rise_into_place_one_after_another_and_all_within_the_slow_token() {
        assert_eq!(entry_offset(0, 0.0), Some(ENTRY_RISE));
        // The second row is still waiting where the first has started.
        let (first, second) = (entry_offset(0, 0.03), entry_offset(1, 0.03));
        assert!(first < second, "{first:?} {second:?}");
        let mut last = ENTRY_RISE + 1.0;
        for step in 0..24 {
            let now = entry_offset(0, step as f32 * 0.01).expect("on its way");
            assert!(now < last && now >= 0.0);
            last = now;
        }
        assert_eq!(entry_offset(0, crate::motion::BASE), None);
        // Row forty waits no longer than row ten, and the whole list
        // has arrived within the longest duration the interface has.
        assert_eq!(entry_offset(40, 0.3), entry_offset(ENTRY_WAVE, 0.3));
        assert_eq!(entry_offset(usize::MAX, crate::motion::SLOW), None);
        assert!(entry_offset(ENTRY_WAVE, crate::motion::SLOW - 0.09).is_some());
    }

    #[test]
    fn an_arrived_row_is_left_exactly_as_it_was_built() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .add_systems(Update, enter_rows);
        let row = app
            .world_mut()
            .spawn((RowEntry::new(3), ui_kit::row_node()))
            .id();
        app.update();
        let below = app.world().get::<Node>(row).expect("the row").top;
        assert_eq!(below, px(ENTRY_RISE), "it starts below its place");
        for _ in 0..40 {
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(core::time::Duration::from_millis(16));
            app.update();
        }
        assert!(app.world().get::<RowEntry>(row).is_none());
        assert_eq!(
            *app.world().get::<Node>(row).expect("the row"),
            ui_kit::row_node()
        );
    }

    #[test]
    fn the_selection_glides_and_arrives_exactly() {
        let (from, to) = (Color::NONE, Color::srgba(1.0, 0.85, 0.25, 0.12));
        assert_eq!(glide(from, to, 0.0), to, "no clock, no animation");
        let step = glide(from, to, 1.0 / 60.0);
        let alpha = step.to_srgba().alpha;
        assert!(alpha > 0.0 && alpha < 0.12, "one frame is {alpha}");
        let mut fill = from;
        let mut frames = 0;
        while fill != to {
            fill = glide(fill, to, 1.0 / 60.0);
            frames += 1;
            assert!(frames < 60, "the fill never arrives");
        }
        assert!(frames >= 3, "a jump: {frames} frames");
        assert!(
            frames as f32 / 60.0 < 2.5 * GLIDE_S,
            "slow: {frames} frames"
        );
        // The same in both directions.
        assert_ne!(glide(to, from, 1.0 / 60.0), from);
    }

    #[test]
    fn a_window_paints_global_row_indices_and_hides_every_row_outside_it() {
        use bevy::ecs::system::RunSystemOnce;
        struct TestRows;
        let mut app = App::new();
        for index in 0..20 {
            app.world_mut().spawn((
                ListRow::<TestRows>(index, PhantomData),
                Node::default(),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ));
            app.world_mut().spawn((
                ListValue::<TestRows>(index, PhantomData),
                Text::new("old"),
                TextColor(Color::WHITE),
            ));
        }
        app.world_mut()
            .run_system_once(|mut paint: ListPaint<TestRows>| {
                paint.paint_window(14, false, 8..15, |index| format!("value {index}"));
            })
            .expect("paint a window");
        for (row, node, background) in app
            .world_mut()
            .query::<(&ListRow<TestRows>, &Node, &BackgroundColor)>()
            .iter(app.world())
        {
            assert_eq!(node.display == Display::Flex, (8..15).contains(&row.0));
            if row.0 == 14 {
                assert_ne!(background.0, Color::NONE);
            }
        }
        for (row, text) in app
            .world_mut()
            .query::<(&ListValue<TestRows>, &Text)>()
            .iter(app.world())
        {
            assert_eq!(
                text.0,
                if (8..15).contains(&row.0) {
                    format!("value {}", row.0)
                } else {
                    "old".to_owned()
                }
            );
        }
        app.world_mut()
            .run_system_once(|mut paint: ListPaint<TestRows>| {
                paint.paint_window(0, false, 0..7, |index| index.to_string());
            })
            .expect("return to the first window");
        for (row, node) in app
            .world_mut()
            .query::<(&ListRow<TestRows>, &Node)>()
            .iter(app.world())
        {
            assert_eq!(node.display == Display::Flex, row.0 < 7);
        }
    }

    /// Home and End reach the ends; a page moves eight rows and stops
    /// at an end rather than wrapping, like every list here.
    #[test]
    fn jumps_reach_the_ends_and_pages_stop_there() {
        assert_eq!(jump_to(5, 40, Jump::Home), 0);
        assert_eq!(jump_to(5, 40, Jump::End), 39);
        assert_eq!(jump_to(5, 40, Jump::PageDown), 13);
        assert_eq!(jump_to(5, 40, Jump::PageUp), 0);
        assert_eq!(jump_to(20, 40, Jump::PageUp), 12);
        assert_eq!(jump_to(35, 40, Jump::PageDown), 39);
        assert_eq!(
            jump_to(0, 0, Jump::End),
            0,
            "an empty list has nowhere to go"
        );
    }

    #[test]
    fn left_steps_down_and_right_or_enter_step_up() {
        assert_eq!(step_of(true, false, false, None), Some(-1));
        assert_eq!(step_of(false, true, false, None), Some(1));
        assert_eq!(step_of(false, false, true, None), Some(1));
        assert_eq!(step_of(false, false, false, None), None);
        // Left and right together: one step, not two that cancel.
        assert_eq!(step_of(true, true, false, None), Some(-1));
    }

    #[test]
    fn a_click_steps_by_the_half_it_lands_on() {
        assert_eq!(step_of(false, false, false, Some(Some(0.0))), Some(-1));
        assert_eq!(step_of(false, false, false, Some(Some(0.49))), Some(-1));
        assert_eq!(step_of(false, false, false, Some(Some(0.5))), Some(1));
        assert_eq!(step_of(false, false, false, Some(Some(1.0))), Some(1));
        // No position yet: a plain click steps up, as it always did.
        assert_eq!(step_of(false, false, false, Some(None)), Some(1));
    }

    #[test]
    fn a_held_row_stays_inside_the_list() {
        assert_eq!(held_row(None, 8), None);
        assert_eq!(held_row(Some(3), 8), Some(3));
        assert_eq!(
            held_row(Some(13), 8),
            Some(7),
            "a shorter list ends on its last row"
        );
        assert_eq!(held_row(Some(2), 0), Some(0));
    }

    #[test]
    fn a_switch_clicks_a_dial_ticks_and_a_move_blips() {
        assert_eq!(sound_for(Some(Feel::Click), true), Some(UiSound::Toggle));
        assert_eq!(sound_for(Some(Feel::Tick), false), Some(UiSound::Slider));
        assert_eq!(sound_for(None, true), Some(UiSound::Navigate));
        assert_eq!(sound_for(None, false), None);
    }
}
