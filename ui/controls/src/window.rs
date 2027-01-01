//! The controls of one program in reading order, one below the other, and what goes on between them
//! (ADR-0024 T6 and T7).

use core::fmt;

use intuence_keys::{BACKSPACE, CTRL, Key, LEFT_ALT, RIGHT_ALT, Stroke};

use crate::canvas::{Canvas, Picture};
use crate::engine::{Engine, Text};
use crate::events::{Event, What};
use crate::field::{Field, FieldMemory};
use crate::layer::Layer;
use crate::look;
use crate::node::{Action, Actions, Change, Changes, Node, Part, Role, States, Turn, Value};
use crate::own::Own;
use crate::reach::Reach;
use crate::units::{Direction, Length, Place, View};

/// How many texts one status label chooses from.
const RANKS: usize = 5;
/// The window's own number in the tree.
const WINDOW: u64 = 1;

/// Why something was not done. Nothing changed then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Refused {
    /// This version can't do it, or this control does not offer it.
    NotSupported,
    /// The field's text would be longer than its memory.
    Full,
    /// The two places are past the text's end, or in the wrong order.
    OutsideTheText,
    /// A field needs a label that names it.
    NoName,
    /// No control has this number.
    NoSuchControl,
    /// The memory that the program gave is too small, or the controls don't fit into the picture.
    NoRoom,
    /// At this scale a control's letters would be larger than the engine draws them
    /// ([`Engine::MOST_PIXELS`]).
    TooLarge,
}

/// What became of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// It meant something to the controls.
    Used,
    /// It is the program's, if it is anybody's.
    Skipped,
}

/// A control, as its program knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(usize);

/// How large a label's words are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelKind {
    Heading,
    Text,
}

/// What a text field is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    ManyLines,
    /// Not supported yet.
    OneLine,
    /// Not supported until the compositor asks for secrets itself (ADR-0022, condition KB6).
    Secret,
}

enum Kind<'a, L> {
    Label(Own),
    /// Its texts, the most important first, and which of them hold now.
    Status {
        texts: [Option<Own>; RANKS],
        hold: [bool; RANKS],
    },
    Field(Field<'a, L>),
}

struct Control<'a, L> {
    kind: Kind<'a, L>,
    /// The size of its words, without the scale for words.
    size: Length,
    /// `None` while it isn't in the tree: a status label with nothing to say.
    number: Option<u64>,
    place: Place,
    stale: bool,
}

impl<L> Control<'_, L> {
    /// A label's words. `None` for a field, and for a status label with nothing to say.
    fn label(&self) -> Option<Own> {
        match &self.kind {
            Kind::Label(words) => Some(*words),
            Kind::Status { texts, hold } => {
                let mut ranks = texts.iter().zip(hold);
                ranks.find_map(|(text, holds)| text.filter(|_| *holds))
            }
            Kind::Field(_) => None,
        }
    }
}

/// The controls of one program.
///
/// The program adds them first, then gives every [`Event`] to [`event`](Self::event), and calls
/// [`show`](Self::show) once a turn. The first event says how large the picture is.
pub struct Window<'a, E: Engine, const CONTROLS: usize> {
    name: Own,
    direction: Direction,
    /// `None` until the size is known, and while the controls don't fit.
    view: Option<View>,
    controls: [Option<Control<'a, E::Line>>; CONTROLS],
    /// Where labels are laid out, each only for as long as it is measured or drawn.
    lines: &'a mut [E::Line],
    next_number: u64,
    has_keyboard: bool,
    /// The control that the keyboard goes to.
    on: Option<usize>,
    changes: Changes,
    /// The whole picture has to be drawn.
    all: bool,
}

/// Its name alone: its fields hold what was typed.
impl<E: Engine, const CONTROLS: usize> fmt::Debug for Window<'_, E, CONTROLS> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Window { .. }")
    }
}

impl<'a, E: Engine, const CONTROLS: usize> Window<'a, E, CONTROLS> {
    /// A window without controls. A label's words need one line of `lines` for each of their bytes,
    /// and one more.
    pub fn new(name: Own, direction: Direction, lines: &'a mut [E::Line]) -> Self {
        let mut changes = Changes::new();
        changes.add(Change::Added(WINDOW));
        Self {
            name,
            direction,
            view: None,
            controls: [const { None }; CONTROLS],
            lines,
            next_number: WINDOW.saturating_add(1),
            has_keyboard: false,
            on: None,
            changes,
            all: true,
        }
    }

    /// Words to read, below the controls that are there already.
    pub fn add_label(&mut self, words: Own, kind: LabelKind) -> Result<Handle, Refused> {
        self.check_room(words)?;
        let size = match kind {
            LabelKind::Heading => look::HEADING,
            LabelKind::Text => look::TEXT,
        };
        self.add(Kind::Label(words), size)
    }

    /// A label for the status: it shows the first of `texts` that holds, and says its changes aloud
    /// (T6 (d)). None holds at first, and the label isn't in the tree then. Its row stays free.
    pub fn add_status(&mut self, texts: &[Own]) -> Result<Handle, Refused> {
        if texts.is_empty() || texts.len() > RANKS {
            return Err(Refused::NoRoom);
        }
        let mut ranks = [None; RANKS];
        for (rank, text) in ranks.iter_mut().zip(texts) {
            self.check_room(*text)?;
            *rank = Some(*text);
        }
        let kind = Kind::Status {
            texts: ranks,
            hold: [false; RANKS],
        };
        self.add(kind, look::TEXT)
    }

    /// A text field, which takes the height that the labels leave. The label `named_by` names it.
    pub fn add_field(
        &mut self,
        kind: FieldKind,
        named_by: Handle,
        help: Option<Own>,
        memory: FieldMemory<'a, E::Line>,
    ) -> Result<Handle, Refused> {
        if kind != FieldKind::ManyLines {
            return Err(Refused::NotSupported);
        }
        // A status label can go away, so it can't be a name.
        let label = self.controls.get(named_by.0).and_then(Option::as_ref);
        if !label.is_some_and(|label| matches!(label.kind, Kind::Label(_))) {
            return Err(Refused::NoName);
        }
        let field = Field::new(named_by.0, help, memory, E::MOST_BYTES).ok_or(Refused::NoRoom)?;
        let handle = self.add(Kind::Field(field), look::TEXT)?;
        self.on = self.on.or(Some(handle.0));
        Ok(handle)
    }

    /// The engine's limit is asked as well as the memory's. A text that is past it would be laid
    /// out as an empty line, and so vanish without a word.
    fn check_room(&self, words: Own) -> Result<(), Refused> {
        let bytes = words.words().len();
        if self.lines.len() <= bytes || bytes > E::MOST_BYTES {
            return Err(Refused::NoRoom);
        }
        Ok(())
    }

    /// Controls are added before the size is known. Later is not supported in this version.
    fn add(&mut self, kind: Kind<'a, E::Line>, size: Length) -> Result<Handle, Refused> {
        if self.view.is_some() {
            return Err(Refused::NotSupported);
        }
        // Counted by a range, here and below: `enumerate` and `position` check for an overflow, and
        // that check could stop the program.
        let mut rooms = (0..CONTROLS).zip(self.controls.iter_mut());
        let Some((at, room)) = rooms.find(|(_, room)| room.is_none()) else {
            return Err(Refused::NoRoom);
        };
        let mut control = Control {
            kind,
            size,
            number: None,
            place: Place::default(),
            stale: true,
        };
        if !matches!(control.kind, Kind::Status { .. }) {
            control.number = Some(give_number(&mut self.next_number, &mut self.changes));
        }
        *room = Some(control);
        Ok(Handle(at))
    }

    /// Whether the text of `rank` holds now, 0 being the most important one of the status label.
    pub fn status(&mut self, handle: Handle, rank: usize, holds: bool) -> Result<(), Refused> {
        let control = self.controls.get_mut(handle.0).and_then(Option::as_mut);
        let control = control.ok_or(Refused::NoSuchControl)?;
        let before = control.label();
        let Kind::Status { texts, hold } = &mut control.kind else {
            return Err(Refused::NotSupported);
        };
        match (texts.get(rank), hold.get_mut(rank)) {
            (Some(Some(_)), Some(hold)) => *hold = holds,
            _ => return Err(Refused::NotSupported),
        }
        let now = control.label();
        if now == before {
            return Ok(());
        }
        control.stale = true;
        match (control.number, now) {
            (None, _) => {
                control.number = Some(give_number(&mut self.next_number, &mut self.changes));
            }
            (Some(number), Some(_)) => self.changes.add(Change::Changed(number, Part::Name)),
            (Some(number), None) => {
                control.number = None;
                self.changes.add(Change::Removed(number));
            }
        }
        Ok(())
    }

    /// Gives the window something that happened.
    pub fn event(&mut self, engine: &mut E, event: &Event) -> Result<Answer, Refused> {
        match event.what {
            What::Size {
                width,
                height,
                scale,
            } => {
                self.arrange(engine, View::new(width, height, scale, self.direction))?;
                Ok(Answer::Used)
            }
            What::KeyboardGained => Ok(self.move_keyboard(self.on, true)),
            What::KeyboardLost => Ok(self.move_keyboard(self.on, false)),
            // The layer has no picture any more, so nothing is drawn from now on.
            What::ScreenGone => {
                self.move_keyboard(self.on, false);
                Ok(Answer::Used)
            }
            What::Words(words) => self.type_words(engine, words.as_str()),
            What::Key { key, .. } if is_backspace(key) => self.backspace(engine),
            _ => Ok(Answer::Skipped),
        }
    }

    /// Asks a control for something, by its number in the tree.
    pub fn act(&mut self, engine: &mut E, number: u64, action: Action<'_>) -> Result<(), Refused> {
        let at = self.at(number)?;
        match action {
            Action::TakeTheKeyboard => {
                self.field(at)?;
                self.move_keyboard(Some(at), self.has_keyboard);
                Ok(())
            }
            Action::ReplaceWords { from, to, words } => {
                self.replace(engine, at, from.at, to.at, words)
            }
            Action::Press | Action::Select { .. } | Action::BringIntoView => {
                Err(Refused::NotSupported)
            }
        }
    }

    fn type_words(&mut self, engine: &mut E, words: &str) -> Result<Answer, Refused> {
        let Some(at) = self.with_keyboard() else {
            return Ok(Answer::Skipped);
        };
        let end = self.field(at)?.cursor().at;
        self.replace(engine, at, end, end, words)?;
        Ok(Answer::Used)
    }

    fn backspace(&mut self, engine: &mut E) -> Result<Answer, Refused> {
        let Some(at) = self.with_keyboard() else {
            return Ok(Answer::Skipped);
        };
        let field = self.field(at)?;
        let (from, end) = (field.before_the_cursor(engine), field.cursor().at);
        self.replace(engine, at, from, end, "")?;
        Ok(Answer::Used)
    }

    /// The one way to a field's words, for keys and for actions.
    fn replace(
        &mut self,
        engine: &mut E,
        at: usize,
        from: usize,
        to: usize,
        words: &str,
    ) -> Result<(), Refused> {
        let control = self.controls.get_mut(at).and_then(Option::as_mut);
        let control = control.ok_or(Refused::NoSuchControl)?;
        let Kind::Field(field) = &mut control.kind else {
            return Err(Refused::NotSupported);
        };
        let done = field.replace(engine, from, to, words)?;
        if let Some(number) = control.number
            && (done.went, done.came) != (0, 0)
        {
            self.changes.add(Change::Words {
                number,
                at: done.at,
                went: done.went,
                came: done.came,
            });
        }
        Ok(())
    }

    /// Moves the keyboard to the control `on`, for as long as the program `has` it.
    fn move_keyboard(&mut self, on: Option<usize>, has: bool) -> Answer {
        let before = self.with_keyboard();
        self.on = on;
        self.has_keyboard = has;
        let now = self.with_keyboard();
        if now == before {
            return Answer::Skipped;
        }
        let mut holder = None;
        for at in [before, now].into_iter().flatten() {
            let control = self.controls.get_mut(at).and_then(Option::as_mut);
            holder = control.and_then(|control| {
                if let Kind::Field(field) = &mut control.kind {
                    field.redraw();
                }
                control.number
            });
        }
        let holder = holder.filter(|_| now.is_some());
        self.changes.add(Change::KeyboardMoved(holder));
        Answer::Used
    }

    /// The control that keys go to, if the program has the keyboard.
    fn with_keyboard(&self) -> Option<usize> {
        self.on.filter(|_| self.has_keyboard)
    }

    fn at(&self, number: u64) -> Result<usize, Refused> {
        let mut controls = (0..CONTROLS).zip(self.controls.iter().flatten());
        let found = controls.find(|(_, control)| control.number == Some(number));
        found.map(|(at, _)| at).ok_or(Refused::NoSuchControl)
    }

    fn field(&self, at: usize) -> Result<&Field<'a, E::Line>, Refused> {
        match self.controls.get(at).and_then(Option::as_ref) {
            Some(Control {
                kind: Kind::Field(field),
                ..
            }) => Ok(field),
            Some(_) => Err(Refused::NotSupported),
            None => Err(Refused::NoSuchControl),
        }
    }

    /// How many bytes the words of a field have.
    pub fn bytes(&self, handle: Handle) -> Result<usize, Refused> {
        Ok(self.field(handle.0)?.bytes())
    }

    /// How many lines of a field are out of view above it.
    pub fn lines_above(&self, handle: Handle) -> Result<usize, Refused> {
        Ok(self.field(handle.0)?.lines_above())
    }

    /// Puts the controls one below the other. The labels get the height that their words need, and
    /// a status label the height of its longest text. The fields share the rest.
    fn arrange(&mut self, engine: &mut E, view: View) -> Result<(), Refused> {
        self.view = None;
        self.all = true;
        let look::Space { margin, gap } = look::space(view.whole().height);
        let area = view.whole().inside(margin);
        // Its words begin and end where a field's box does.
        let label = Reach::of_a_label(area.longer(look::LABEL_ROOM));
        let mut used = Length::ZERO;
        let mut fields: usize = 0;
        for control in self.controls.iter_mut().flatten() {
            let size = view.scale().words(control.size);
            let (pixels, of) = view.letters(size);
            if pixels > i64::from(E::MOST_PIXELS).saturating_mul(of) {
                return Err(Refused::TooLarge);
            }
            let line_height = engine.line_height(size);
            let mut lines_of = |words: Own| {
                let mut count = 0_usize;
                let text = Text::own(words);
                engine.lay_out(text, 0, size, label.words.length, &mut |_| {
                    count = count.saturating_add(1);
                });
                count
            };
            let (place, lines) = match &control.kind {
                Kind::Label(words) => (label.letters, lines_of(*words)),
                Kind::Status { texts, .. } => {
                    let texts = texts.iter().flatten();
                    let lines = texts.map(|words| lines_of(*words)).max().unwrap_or(0);
                    (label.letters, lines)
                }
                Kind::Field(_) => {
                    fields = fields.saturating_add(1);
                    (area, 0)
                }
            };
            control.place = Place {
                height: line_height.times(lines),
                ..place
            };
            used = used.plus(control.place.height).plus(gap);
        }
        let rest = area.height.minus(used.minus(gap));
        if rest < Length::ZERO {
            return Err(Refused::NoRoom);
        }
        let mut top = area.top;
        for control in self.controls.iter_mut().flatten() {
            control.place.top = top;
            if let Kind::Field(field) = &mut control.kind {
                control.place.height = rest.share(fields);
                let size = view.scale().words(control.size);
                if !field.arrange(engine, control.place, size) {
                    return Err(Refused::NoRoom);
                }
            }
            top = control.place.bottom().plus(gap);
            if let Some(number) = control.number {
                self.changes.add(Change::Changed(number, Part::Place));
            }
        }
        self.view = Some(view);
        Ok(())
    }

    /// Draws what changed into the layer's picture, and has the layer show it. Does nothing until
    /// the size is known, and nothing once the layer has no picture any more.
    pub fn show(&mut self, engine: &mut E, layer: &mut impl Layer) {
        let Some(view) = self.view else {
            return;
        };
        let all = core::mem::replace(&mut self.all, false);
        if all && let Some(mut picture) = layer.picture() {
            Canvas::new(&mut picture, view, view.whole()).fill(view.whole(), look::GROUND);
        }
        for (at, control) in (0..CONTROLS).zip(self.controls.iter_mut()) {
            let Some(control) = control else {
                continue;
            };
            let has_keyboard = self.has_keyboard && self.on == Some(at);
            if let Kind::Field(field) = &mut control.kind {
                if all {
                    field.redraw();
                }
                control.stale = field.is_stale();
            }
            if !(control.stale || all) {
                continue;
            }
            let Some(mut picture) = layer.picture() else {
                return;
            };
            let changed = control.draw(engine, self.lines, view, has_keyboard, &mut picture);
            control.stale = false;
            if !all {
                layer.show(view.pixels(changed));
            }
        }
        if all {
            // The whole picture, with the pixels at its edges that are no whole unit.
            layer.show(view.every_pixel());
        }
    }

    /// The window itself, the root of the tree.
    pub fn root(&self) -> Node<'_> {
        Node {
            number: WINDOW,
            role: Role::Window,
            name: self.name.words(),
            named_by: None,
            help: None,
            value: None,
            states: States::NONE,
            actions: Actions::NONE,
            place: self.view.map(|view| view.whole()).unwrap_or_default(),
        }
    }

    /// The window's children, in reading order.
    pub fn children(&self) -> impl Iterator<Item = Node<'_>> + '_ {
        let controls = (0..CONTROLS).zip(self.controls.iter());
        controls.filter_map(|(at, control)| self.node(at, control.as_ref()?))
    }

    fn node<'t>(&'t self, at: usize, control: &'t Control<'a, E::Line>) -> Option<Node<'t>> {
        let number = control.number?;
        let mut node = Node {
            number,
            role: Role::Label,
            name: "",
            named_by: None,
            help: None,
            value: None,
            states: States::NONE,
            actions: Actions::NONE,
            place: control.place,
        };
        match &control.kind {
            Kind::Label(words) => node.name = words.words(),
            Kind::Status { .. } => {
                node.name = control.label()?.words();
                node.states = States::SAY_CHANGES_ALOUD;
            }
            Kind::Field(field) => {
                let label = self.controls.get(field.named_by)?.as_ref()?;
                node.role = Role::TextField;
                node.name = label.label()?.words();
                node.named_by = label.number;
                node.help = field.help.map(Own::words);
                node.value = Some(Value {
                    words: field.words(),
                    selection: (field.cursor(), field.cursor()),
                });
                node.states = States::CAN_HAVE_THE_KEYBOARD.and(States::MANY_LINES);
                if self.with_keyboard() == Some(at) {
                    node.states = node.states.and(States::HAS_THE_KEYBOARD);
                }
                node.actions = Actions::TAKE_THE_KEYBOARD.and(Actions::REPLACE_WORDS);
            }
        }
        Some(node)
    }

    /// What changed since this was asked last (T6 (c)). `None` if nothing did.
    pub fn changes(&mut self) -> Option<Turn> {
        self.changes.tell()
    }
}

impl<L: Clone + Default + PartialEq> Control<'_, L> {
    /// Draws what is behind of it, and says where.
    fn draw<E: Engine<Line = L>>(
        &mut self,
        engine: &mut E,
        lines: &mut [L],
        view: View,
        has_keyboard: bool,
        picture: &mut Picture<'_>,
    ) -> Place {
        let mut canvas = Canvas::new(picture, view, self.place);
        let label = self.label();
        if let Kind::Field(field) = &mut self.kind {
            return field.draw(engine, self.place, has_keyboard, &mut canvas);
        }
        canvas.fill(self.place, look::GROUND);
        let Some(words) = label else {
            return self.place;
        };
        let reach = Reach::of_a_label(self.place);
        let text = Text::own(words);
        let size = view.scale().words(self.size);
        let line_height = engine.line_height(size);
        let mut count = 0_usize;
        // The same length as in `arrange`, which counted the lines.
        engine.lay_out(text, 0, size, reach.words.length, &mut |line| {
            if let Some(record) = lines.get_mut(count) {
                *record = line;
                count = count.saturating_add(1);
            }
        });
        for (number, line) in (0..count).zip(lines.iter()) {
            let row = |place: Place| Place {
                top: place.top.plus(line_height.times(number)),
                height: line_height,
                ..place
            };
            let mut canvas = canvas.cut_to(row(reach.letters));
            let place = row(reach.words);
            engine.draw(text, size, line, place, look::INK, &mut canvas);
        }
        self.place
    }
}

/// A number that no control had before, and the news that a control has it.
fn give_number(next: &mut u64, changes: &mut Changes) -> u64 {
    let number = *next;
    *next = next.saturating_add(1);
    changes.add(Change::Added(number));
    number
}

/// Backspace, pressed or held, and alone or with Shift. With Control or Alt it is no key of this
/// version.
fn is_backspace(key: Key) -> bool {
    key.usage == BACKSPACE
        && key.stroke != Stroke::Released
        && key.modifiers & (CTRL | LEFT_ALT | RIGHT_ALT) == 0
}
