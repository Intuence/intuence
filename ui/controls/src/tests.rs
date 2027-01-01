//! The controls' tests. Each one of the label and the field runs on three engines ([`engines`]).
//! Two are false, so that what holds for English alone is found out (ADR-0024, test X7). The third
//! is the real one, with a font that is made up. What only it can show has tests of its own
//! ([`drawn`]).

mod drawn;
pub(crate) mod engines;
#[path = "../../typography/src/tests/public_types.rs"]
mod public_types;

use intuence_keys::{
    BACKSPACE, ESCAPE, Fit, Key, LEFT_CTRL, LEFT_SHIFT, Layout, NUM_LOCK, RIGHT_ALT, Row, Stroke,
    TAB, Types, US,
};

use crate::look::{GROUND, INK, QUIET_LINE};
use crate::own;
use crate::*;
use engines::{Line, Script, Toy, engine_of, font_with};
use public_types::public_types;

/// What the tests' program is made of: a heading that names the field, words, a row for one line of
/// status, the field, and a row for another.
struct Desk {
    window: Window<'static, Toy, 6>,
    engine: Toy,
    layer: MemoryLayer<'static>,
    width: usize,
    above: Handle,
    field: Handle,
    status: Handle,
    size: What,
    answers: Vec<Result<Answer, Refused>>,
}

/// Memory for a test, which lives until its process ends.
fn kept<T: 'static>(things: Vec<T>) -> &'static mut [T] {
    Box::leak(things.into_boxed_slice())
}

fn memory(bytes: usize) -> FieldMemory<'static, Line> {
    FieldMemory {
        words: kept(vec![0; bytes]),
        lines: kept(vec![Line::default(); bytes + 1]),
    }
}

fn empty_window(script: Script) -> Window<'static, Toy, 6> {
    let lines = kept(vec![Line::default(); 64]);
    Window::new(own!("Typing"), script.direction(), lines)
}

fn press(usage: u16, modifiers: u8) -> Input {
    Input::Key {
        time: 0,
        key: Key {
            usage,
            stroke: Stroke::Pressed,
            modifiers,
        },
        keys_lost: false,
    }
}

/// The key of the US layout that types `character`.
fn key_for(character: char) -> Input {
    let mut both = [0, LEFT_SHIFT].into_iter().enumerate();
    let found = both.find_map(|(layer, modifiers)| {
        let mut rows = US.rows.iter();
        let row = rows.find(|row| match row.layers[layer] {
            Types::Words(words) => words.chars().eq([character]),
            _ => false,
        })?;
        Some(press(row.usage, modifiers))
    });
    found.expect("a character of the US layout")
}

impl Desk {
    /// 640 by 480 pixels, with the keyboard. The field has room for eleven lines, and each of them
    /// for 576 units.
    fn new(script: Script) -> Self {
        Self::with(script, (640, 480), Scale::PLAIN, 4_096)
    }

    fn with(script: Script, size: (i32, i32), scale: Scale, bytes: usize) -> Self {
        Self::with_engine(Toy::new(script), size, scale, bytes)
    }

    fn with_engine(engine: Toy, (width, height): (i32, i32), scale: Scale, bytes: usize) -> Self {
        let mut window = empty_window(engine.script);
        let heading = window.add_label(own!("Type here"), LabelKind::Heading);
        let heading = heading.unwrap();
        let read = own!("These are words to read.");
        window.add_label(read, LabelKind::Text).unwrap();
        let above = window.add_status(&[own!("There is more above.")]);
        let help = Some(own!("Enter begins a new line."));
        let field = window.add_field(FieldKind::ManyLines, heading, help, memory(bytes));
        let field = field.unwrap();
        let status = window.add_status(&[
            own!("Press it again."),
            own!("Some keys are lost."),
            own!("The field is full."),
            own!("The pad is off."),
            own!("The rest is here."),
        ]);
        let pixels = (width * height) as usize;
        let (drawn, shown) = (kept(vec![0; pixels]), kept(vec![0; pixels]));
        let size = What::Size {
            width,
            height,
            scale,
        };
        let mut desk = Self {
            window,
            engine,
            layer: MemoryLayer::new(drawn, shown, (width, height), &US).unwrap(),
            width: width as usize,
            above: above.unwrap(),
            field,
            status: status.unwrap(),
            size,
            answers: Vec::new(),
        };
        desk.other(size);
        desk.other(What::KeyboardGained);
        desk
    }

    /// Lets the window have everything in `input`, and draws after each event.
    fn give(&mut self, input: Vec<Input>) {
        self.layer.give(kept(input));
        while let Some(event) = self.layer.next() {
            let answer = self.window.event(&mut self.engine, &event);
            self.answers.push(answer);
            self.show();
        }
    }

    fn show(&mut self) {
        self.window.show(&mut self.engine, &mut self.layer);
        let same = self.layer.drawn() == self.layer.shown();
        assert!(same, "something was drawn and not shown");
    }

    fn other(&mut self, what: What) {
        self.give(vec![Input::Other(Event { time: 0, what })]);
    }

    fn keys(&mut self, words: &str) {
        self.give(words.chars().map(key_for).collect());
    }

    fn backspace(&mut self, times: usize) {
        self.give(vec![press(BACKSPACE, 0); times]);
    }

    fn act(&mut self, action: Action<'_>) -> Result<(), Refused> {
        let number = self.node().number;
        let done = self.window.act(&mut self.engine, number, action);
        self.show();
        done
    }

    /// The action that puts `words` in place of all from the byte `from` on.
    fn put(&mut self, from: usize, words: &str) -> Result<(), Refused> {
        let to = self.words().len();
        self.act(replace(from, to, words))
    }

    /// The field, as the tree shows it.
    fn node(&self) -> Node<'_> {
        let mut children = self.window.children();
        children.find(|node| node.role == Role::TextField).unwrap()
    }

    fn words(&self) -> String {
        self.node().value.unwrap().words.to_owned()
    }

    fn picture(&self) -> Vec<u32> {
        self.layer.shown().to_vec()
    }

    /// Draws all of it anew. Whether that gives the picture that was there.
    fn same_drawn_anew(&mut self) -> bool {
        let before = self.picture();
        self.other(self.size);
        before == self.picture()
    }

    fn pixel(&self, x: usize, y: usize) -> u32 {
        self.layer.shown()[y * self.width + x]
    }

    /// Where the cursor is, at 640 by 480 pixels: its row, and its first and last column. Only the
    /// cursor is as high as its row.
    fn cursor(&self) -> Option<(usize, usize, usize)> {
        for row in 0..11 {
            let high = |x: &usize| (0..24).all(|y| self.pixel(*x, 146 + 24 * row + y) == INK);
            let columns: Vec<usize> = (32..608).filter(high).collect();
            if let (Some(first), Some(last)) = (columns.first(), columns.last()) {
                assert_eq!(last - first + 1, columns.len(), "two cursors");
                return Some((row, *first, *last));
            }
        }
        None
    }

    fn tree(&self) -> String {
        let mut tree = line_of(&self.window.root());
        for node in self.window.children() {
            tree += "  ";
            tree += &line_of(&node);
        }
        tree
    }
}

fn replace(from: usize, to: usize, words: &str) -> Action<'_> {
    let position = |at| Position {
        at,
        side: Side::Before,
    };
    Action::ReplaceWords {
        from: position(from),
        to: position(to),
        words,
    }
}

/// One node in words. The tests alone may print a field's words.
fn line_of(node: &Node<'_>) -> String {
    let place = [
        node.place.start,
        node.place.top,
        node.place.length,
        node.place.height,
    ];
    let place = place.map(|length| length.in_parts() / 64);
    let mut line = format!("{} {:?} {:?} {place:?}", node.number, node.role, node.name);
    if let Some(label) = node.named_by {
        line += &format!(" named by {label}");
    }
    if let Some(help) = node.help {
        line += &format!(" help {help:?}");
    }
    if let Some(value) = node.value {
        let (from, to) = value.selection;
        assert_eq!(from, to);
        line += &format!(" words {:?} cursor {} {:?}", value.words, to.at, to.side);
    }
    for (state, name) in [
        (States::CAN_HAVE_THE_KEYBOARD, "can have the keyboard"),
        (States::HAS_THE_KEYBOARD, "has the keyboard"),
        (States::MANY_LINES, "many lines"),
        (States::SAY_CHANGES_ALOUD, "say changes aloud"),
    ] {
        if node.states.has(state) {
            line += &format!("; {name}");
        }
    }
    for (action, name) in [
        (Actions::TAKE_THE_KEYBOARD, "take the keyboard"),
        (Actions::REPLACE_WORDS, "replace words"),
    ] {
        if node.actions.has(action) {
            line += &format!("; to {name}");
        }
    }
    line + "\n"
}

/// Numbers that look random and are the same in every run.
pub(crate) struct Dice(pub(crate) u64);

impl Dice {
    pub(crate) fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % count as u64) as usize
    }
}

// The tree (X8).

#[test]
fn the_tree_says_what_there_is() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        let before = concat!(
            "1 Window \"Typing\" [0, 0, 640, 480]\n",
            // A label's box begins 8 units before its words, and ends 8 behind them.
            "  2 Label \"Type here\" [16, 24, 608, 42]\n",
            "  3 Label \"These are words to read.\" [16, 74, 608, 24]\n",
            "  4 TextField \"Type here\" [24, 138, 592, 286] named by 2",
            " help \"Enter begins a new line.\" words \"\" cursor 0 Before",
            "; can have the keyboard; has the keyboard; many lines",
            "; to take the keyboard; to replace words\n",
        );
        assert_eq!(desk.tree(), before, "{script:?}");

        desk.keys("sun\n");
        desk.window.status(desk.above, 0, true).unwrap();
        desk.window.status(desk.status, 2, true).unwrap();
        desk.other(What::KeyboardLost);
        let after = concat!(
            "1 Window \"Typing\" [0, 0, 640, 480]\n",
            "  2 Label \"Type here\" [16, 24, 608, 42]\n",
            "  3 Label \"These are words to read.\" [16, 74, 608, 24]\n",
            "  5 Label \"There is more above.\" [16, 106, 608, 24]; say changes aloud\n",
            "  4 TextField \"Type here\" [24, 138, 592, 286] named by 2",
            " help \"Enter begins a new line.\" words \"sun\\n\" cursor 4 After",
            "; can have the keyboard; many lines",
            "; to take the keyboard; to replace words\n",
            "  6 Label \"The field is full.\" [16, 432, 608, 24]; say changes aloud\n",
        );
        assert_eq!(desk.tree(), after, "{script:?}");
    }
}

#[test]
fn a_key_and_an_action_do_the_same() {
    for script in Script::ALL {
        let mut keys = Desk::new(script);
        let mut actions = Desk::new(script);
        for (typed, removed, left) in [("sun tan\nson", 1, "sun tan\nso"), ("s ", 2, "sun tan\nso")]
        {
            keys.keys(typed);
            keys.backspace(removed);
            let from = actions.words().len();
            actions.put(from, typed).unwrap();
            let end = actions.words().len();
            actions.put(end - removed, "").unwrap();
            assert_eq!(keys.words(), left, "{script:?}");
            assert_eq!(keys.tree(), actions.tree(), "{script:?}");
            assert!(keys.picture() == actions.picture(), "{script:?}");
        }
        // The keyboard comes by an action as well, and only while the program has it.
        actions.act(Action::TakeTheKeyboard).unwrap();
        assert_eq!(keys.tree(), actions.tree());
        actions.other(What::KeyboardLost);
        actions.act(Action::TakeTheKeyboard).unwrap();
        assert!(!actions.node().states.has(States::HAS_THE_KEYBOARD));
    }
}

#[test]
fn a_control_refuses_what_its_node_does_not_offer() {
    let mut desk = Desk::new(Script::Plain);
    desk.keys("sun");
    desk.window.status(desk.status, 0, true).unwrap();
    let nodes: Vec<(u64, Actions)> = desk
        .window
        .children()
        .map(|n| (n.number, n.actions))
        .collect();
    assert_eq!(nodes.len(), 4);
    let tree = desk.tree();
    let position = Position {
        at: 0,
        side: Side::Before,
    };
    let select = Action::Select {
        from: position,
        to: position,
    };
    for (number, actions) in nodes {
        for (action, offered) in [
            (Action::Press, false),
            (select, false),
            (Action::BringIntoView, false),
            (
                Action::TakeTheKeyboard,
                actions.has(Actions::TAKE_THE_KEYBOARD),
            ),
            // It changes nothing where it is offered.
            (replace(3, 3, ""), actions.has(Actions::REPLACE_WORDS)),
        ] {
            let done = desk.window.act(&mut desk.engine, number, action);
            let expected = if offered {
                Ok(())
            } else {
                Err(Refused::NotSupported)
            };
            assert_eq!(done, expected, "{number} {action:?}");
            assert_eq!(desk.tree(), tree);
        }
    }
    // The window itself, a status label with nothing to say, and nobody.
    for number in [0, 1, 6, u64::MAX] {
        let done = desk.window.act(&mut desk.engine, number, Action::Press);
        assert_eq!(done, Err(Refused::NoSuchControl), "{number}");
    }
}

#[test]
fn what_can_not_be_made() {
    let mut window = empty_window(Script::Plain);
    let name = window.add_label(own!("Name"), LabelKind::Text).unwrap();
    let status = window.add_status(&[own!("Status")]).unwrap();
    let mut add = |kind, name, memory| window.add_field(kind, name, None, memory);
    let not_supported = Err(Refused::NotSupported);
    assert_eq!(add(FieldKind::OneLine, name, memory(8)), not_supported);
    assert_eq!(add(FieldKind::Secret, name, memory(8)), not_supported);
    // Named by a label that can go away, by nothing, and by another field.
    let no_name = Err(Refused::NoName);
    assert_eq!(add(FieldKind::ManyLines, status, memory(8)), no_name);
    let field = add(FieldKind::ManyLines, name, memory(8)).unwrap();
    assert_eq!(add(FieldKind::ManyLines, field, memory(8)), no_name);
    // Memory for one line too few, and for more than the engine lays out.
    let too_few = FieldMemory {
        words: kept(vec![0; 8]),
        lines: kept(vec![Line::default(); 8]),
    };
    let no_room = Err(Refused::NoRoom);
    assert_eq!(add(FieldKind::ManyLines, name, too_few), no_room);
    assert_eq!(add(FieldKind::ManyLines, name, memory(4_097)), no_room);

    // Words that are longer than the memory for a label's lines, no texts and too many, and one
    // control more than there is room for.
    let fits = own!("123456789012345678901234567890123456789012345678901234567890123");
    let long = own!("1234567890123456789012345678901234567890123456789012345678901234");
    assert_eq!(window.add_label(long, LabelKind::Text), no_room);
    assert_eq!(window.add_status(&[long]), no_room);
    assert_eq!(window.add_status(&[]), no_room);
    assert_eq!(window.add_status(&[own!("a"); 6]), no_room);
    for _ in 0..3 {
        window.add_label(fits, LabelKind::Text).unwrap();
    }
    assert_eq!(window.add_label(own!("More"), LabelKind::Text), no_room);

    // Once the size is known, nothing is added.
    let mut desk = Desk::new(Script::Plain);
    let late = desk.window.add_label(own!("Late"), LabelKind::Text);
    assert_eq!(late, not_supported);
}

#[test]
fn changes_are_told_once_a_turn_in_numbered_lists() {
    let mut desk = Desk::new(Script::Pretend);
    let told = |desk: &mut Desk| {
        let turn = desk.window.changes()?;
        Some((turn.number, turn.changes().collect::<Vec<_>>()))
    };
    let (number, changes) = told(&mut desk).unwrap();
    assert_eq!(number, 1);
    assert_eq!(changes[..4], [1, 2, 3, 4].map(Change::Added));
    assert_eq!(
        changes[4..7],
        [2, 3, 4].map(|n| Change::Changed(n, Part::Place))
    );
    assert_eq!(changes[7..], [Change::KeyboardMoved(Some(4))]);
    assert_eq!(told(&mut desk), None);

    // Backspace takes the letter "su", and then has nothing left to take.
    desk.keys("su");
    desk.backspace(2);
    let words = |at, went, came| Change::Words {
        number: 4,
        at,
        went,
        came,
    };
    let expected = vec![words(0, 0, 1), words(1, 0, 1), words(0, 2, 0)];
    assert_eq!(told(&mut desk), Some((2, expected)));

    desk.window.status(desk.status, 3, true).unwrap();
    desk.window.status(desk.status, 1, true).unwrap();
    desk.window.status(desk.status, 1, true).unwrap();
    desk.window.status(desk.status, 1, false).unwrap();
    desk.window.status(desk.status, 3, false).unwrap();
    desk.other(What::KeyboardLost);
    let expected = vec![
        Change::Added(5),
        Change::Changed(5, Part::Name),
        Change::Changed(5, Part::Name),
        Change::Removed(5),
        Change::KeyboardMoved(None),
    ];
    assert_eq!(told(&mut desk), Some((3, expected)));

    // One change more than a list holds: a number is left out, and the next one follows on.
    for change in 0..17 {
        desk.window.status(desk.status, 0, change % 2 == 0).unwrap();
    }
    let (number, changes) = told(&mut desk).unwrap();
    assert_eq!((number, changes.len()), (5, 16));
    desk.window.status(desk.status, 0, false).unwrap();
    assert_eq!(told(&mut desk).unwrap().0, 6);
}

#[test]
fn a_status_label_shows_the_first_text_that_holds() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        let empty = desk.picture();
        let said = |desk: &Desk| {
            let mut children = desk.window.children();
            let label = children.find(|node| node.states.has(States::SAY_CHANGES_ALOUD))?;
            Some((label.number, label.name.to_owned()))
        };
        for (rank, holds, expected) in [
            (2, true, Some((5, "The field is full."))),
            (3, true, Some((5, "The field is full."))),
            (0, true, Some((5, "Press it again."))),
            (2, false, Some((5, "Press it again."))),
            (0, false, Some((5, "The pad is off."))),
            (3, false, None),
            // It comes back as another node.
            (4, true, Some((6, "The rest is here."))),
            (1, true, Some((6, "Some keys are lost."))),
        ] {
            desk.window.status(desk.status, rank, holds).unwrap();
            desk.show();
            let expected = expected.map(|(number, name): (u64, &str)| (number, name.to_owned()));
            assert_eq!(said(&desk), expected, "{script:?} {rank} {holds}");
            assert_eq!(desk.picture() == empty, expected.is_none());
        }
        // Ranks that they don't have, and controls that are no status label.
        for (label, rank) in [(desk.above, 1), (desk.status, 5)] {
            let refused = desk.window.status(label, rank, true);
            assert_eq!(refused, Err(Refused::NotSupported));
        }
        let refused = desk.window.status(desk.field, 0, true);
        assert_eq!(refused, Err(Refused::NotSupported));
    }
}

// The field's words (X7).

#[test]
fn backspace_removes_one_whole_letter() {
    for (script, typed, times, left) in [
        (Script::Plain, "su", 1, "s"),
        (Script::Pretend, "su", 1, ""),
        (Script::Plain, "sun", 2, "s"),
        (Script::Pretend, "sun", 2, ""),
        (Script::Plain, "a\n", 1, "a"),
        (Script::Pretend, "a\n", 1, "a"),
        // Characters of two and three bytes, and a letter with a separate accent.
        (Script::Plain, "aé", 1, "a"),
        (Script::Plain, "a€", 1, "a"),
        (Script::Plain, "ae\u{301}", 1, "a"),
        (Script::Pretend, "ske\u{301}", 1, "s"),
        (Script::Plain, "", 3, ""),
    ] {
        for script in script.alike() {
            let mut desk = Desk::new(*script);
            desk.put(0, typed).unwrap();
            desk.backspace(times);
            assert_eq!(desk.words(), left, "{script:?} {typed:?}");
            assert_eq!(*desk.answers.last().unwrap(), Ok(Answer::Used));
        }
    }
}

#[test]
fn a_held_backspace_goes_on_and_a_released_one_does_nothing() {
    let mut desk = Desk::new(Script::Plain);
    desk.keys("suns");
    let with = |stroke, modifiers| Input::Key {
        time: 0,
        key: Key {
            usage: BACKSPACE,
            stroke,
            modifiers,
        },
        keys_lost: false,
    };
    for (stroke, modifiers, left) in [
        (Stroke::Pressed, 0, "sun"),
        (Stroke::Repeated, 0, "su"),
        (Stroke::Released, 0, "su"),
        (Stroke::Pressed, LEFT_SHIFT, "s"),
        (Stroke::Pressed, LEFT_CTRL, "s"),
        (Stroke::Pressed, RIGHT_ALT, "s"),
    ] {
        desk.give(vec![with(stroke, modifiers)]);
        assert_eq!(desk.words(), left, "{stroke:?} {modifiers}");
    }
}

#[test]
fn where_words_can_be_replaced() {
    let mut desk = Desk::new(Script::Pretend);
    desk.put(0, "sun tan").unwrap();
    for (from, to, refusal) in [
        (0, 3, Refused::NotSupported),
        (3, 3, Refused::NotSupported),
        (8, 8, Refused::OutsideTheText),
        (0, 8, Refused::OutsideTheText),
        (7, 0, Refused::OutsideTheText),
        (0, usize::MAX, Refused::OutsideTheText),
        (usize::MAX, usize::MAX, Refused::OutsideTheText),
    ] {
        let done = desk.act(replace(from, to, "x"));
        assert_eq!(done, Err(refusal), "{from} {to}");
        assert_eq!(desk.words(), "sun tan");
    }
    // The byte 5 is inside the letter "ta", which goes whole.
    desk.put(5, "x").unwrap();
    assert_eq!(desk.words(), "sun x");
    desk.put(0, "").unwrap();
    assert_eq!(desk.words(), "");
}

#[test]
fn a_field_takes_all_or_nothing() {
    let mut desk = Desk::new(Script::Plain);
    let almost = "x".repeat(4_095);
    desk.put(0, &almost).unwrap();
    assert_eq!(desk.put(4_095, "yz"), Err(Refused::Full));
    // One character of two bytes, with room for one.
    assert_eq!(desk.put(4_095, "é"), Err(Refused::Full));
    assert!(desk.words() == almost);
    desk.keys("y");
    assert_eq!(*desk.answers.last().unwrap(), Ok(Answer::Used));
    let full = desk.words();
    assert_eq!(full.len(), 4_096);
    assert_eq!(desk.window.bytes(desk.field), Ok(4_096));
    desk.keys("z");
    assert_eq!(*desk.answers.last().unwrap(), Err(Refused::Full));
    assert!(desk.words() == full);
    desk.backspace(1);
    assert!(desk.words() == almost);
}

/// A field takes no words from outside that the engine can't treat (T3 (d)).
#[test]
fn words_without_a_treatment_are_refused() {
    let mut desk = Desk::new(Script::Plain);
    desk.engine.treats_all = false;
    for words in ["é", "a\u{202E}b", "\u{200B}", "a\tb", "\u{7F}"] {
        assert_eq!(desk.put(0, words), Err(Refused::NotSupported), "{words:?}");
        assert_eq!(desk.words(), "");
    }
    desk.put(0, "a b\n~").unwrap();
    assert_eq!(desk.words(), "a b\n~");
}

/// A line feed ends a line in a field of many lines, and in no other words from outside (T3 (d)).
#[test]
fn only_the_words_of_a_field_end_a_line_with_a_line_feed() {
    for (text, lines, outside) in [
        (Text::typed_in_lines("a\nb"), 2, true),
        (Text::from_outside("a\nb"), 1, true),
        (Text::own(own!("a b")), 1, false),
    ] {
        let mut engine = Toy::new(Script::Plain);
        let (size, length) = (Length::units(16), Length::units(100));
        let mut given = 0;
        engine.lay_out(text, 0, size, length, &mut |_| given += 1);
        assert_eq!(given, lines, "{:?}", text.words());
        assert_eq!(text.is_from_outside(), outside, "{:?}", text.words());
    }
}

// The cursor and the view.

#[test]
fn the_cursor_stands_at_the_end_of_the_words() {
    // At a scale of 100, the field's words begin 32 pixels from the side. Plain letters are 8
    // pixels wide. In the pretend script, "sun tan" is "su" joined to "n", a space, and "ta" joined
    // to "n": 10 and 8 and 10 pixels, from the right.
    for (script, words, row, first) in [
        (Script::Plain, "", 0, 32),
        (Script::Pretend, "", 0, 606),
        (Script::Plain, "sun tan", 0, 32 + 56),
        (Script::Pretend, "sun tan", 0, 606 - 28),
        (Script::Plain, "sun\n", 1, 32),
        (Script::Pretend, "sun\n", 1, 606),
        (Script::Plain, "sun\n\nm", 2, 40),
        (Script::Pretend, "sun\n\nm", 2, 598),
    ] {
        for script in script.alike() {
            let mut desk = Desk::new(*script);
            desk.keys(words);
            let expected = Some((row, first, first + 1));
            assert_eq!(desk.cursor(), expected, "{script:?} {words:?}");
            desk.other(What::KeyboardLost);
            assert_eq!(desk.cursor(), None);
        }
    }
    // Behind the spaces at a line's end it stays at the edge: 72 letters fill a line.
    for (script, first, next) in [
        (Script::Plain, 606, 40),
        (Script::Font, 606, 40),
        (Script::Pretend, 32, 598),
    ] {
        let mut desk = Desk::new(script);
        desk.put(0, &("m".to_owned() + &" ".repeat(90))).unwrap();
        assert_eq!(desk.cursor(), Some((0, first, first + 1)));
        // And the next word begins a new line.
        desk.keys("m");
        assert_eq!(desk.cursor(), Some((1, next, next + 1)));
    }
}

#[test]
fn the_line_with_the_cursor_is_in_view_and_no_row_is_wasted() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        let first = desk.picture();
        // Fifteen lines in a field of eleven: the words, line by line, and all the way back.
        for line in 0..15_usize {
            let above = line.saturating_sub(10);
            assert_eq!(desk.window.lines_above(desk.field), Ok(above), "{line}");
            assert_eq!(desk.cursor().unwrap().0, line - above, "{line}");
            desk.keys("m\n");
        }
        for line in (0..15_usize).rev() {
            desk.backspace(2);
            let above = line.saturating_sub(10);
            assert_eq!(desk.window.lines_above(desk.field), Ok(above), "{line}");
            assert_eq!(desk.cursor().unwrap().0, line - above, "{line}");
        }
        assert!(desk.picture() == first);
        let refused = desk.window.lines_above(desk.status);
        assert_eq!(refused, Err(Refused::NotSupported));
        assert_eq!(desk.window.bytes(desk.status), refused);
    }
}

// The picture (X9 and X10).

/// Two desks type the same. One draws what changed, and the other all of it.
#[test]
fn drawing_what_changed_gives_the_whole_picture() {
    let pieces = [
        "s",
        "u",
        "n",
        " ",
        "\n",
        "tan ",
        "a\u{301}",
        "sunsunsunsunsun",
        "\nm\nm",
    ];
    // By how many lines the view went down, from one step to the next.
    let mut moves = Vec::new();
    // At 110 percent a line is 26.4 pixels high, so the picture can't be moved.
    for all in [100, 110, 150] {
        let (width, height) = (336 * i32::from(all) / 100, 292 * i32::from(all) / 100);
        let scale = Scale::new(all, 100).unwrap();
        for script in Script::ALL {
            let desk = || Desk::with(script, (width, height), scale, 256);
            let (mut changed, mut whole) = (desk(), desk());
            let above = |desk: &Desk| desk.window.lines_above(desk.field).unwrap() as isize;
            let mut dice = Dice(445);
            for step in 0..200 {
                let before = above(&changed);
                let end = changed.words().len();
                let (from, words) = match dice.below(10) {
                    0..7 => (end, pieces[dice.below(pieces.len())]),
                    7..9 => (end - dice.below(4).min(end), ""),
                    _ => (end - dice.below(40).min(end), "m"),
                };
                if changed.words().is_char_boundary(from) && end + words.len() <= 256 {
                    changed.put(from, words).unwrap();
                    whole.put(from, words).unwrap();
                }
                whole.other(What::Size {
                    width,
                    height,
                    scale,
                });
                let same = changed.picture() == whole.picture();
                assert!(same, "{all} {script:?} {step} {:?}", changed.words());
                moves.push(above(&changed) - before);
            }
        }
    }
    for expected in [0, 1, 2, -1] {
        assert!(moves.contains(&expected), "no move by {expected}");
    }
}

#[test]
fn nothing_leaves_its_row() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        desk.keys("m\n");
        let before = desk.picture();
        // A thousand accents on one letter, in the second row.
        let pile = "m".to_owned() + &"\u{301}".repeat(1_000);
        desk.put(2, &pile).unwrap();
        let after = desk.picture();
        assert!(before != after);
        let row = 146 + 24..146 + 48;
        for (at, (before, after)) in before.iter().zip(&after).enumerate() {
            let (x, y) = (at % 640, at / 640);
            let inside = row.contains(&y) && (32..608).contains(&x);
            assert!(before == after || inside, "{script:?} {x} {y}");
        }
    }
}

/// One key goes over the text a fixed number of times, also when the text is one letter with a pile
/// of accents. So twice the accents cost twice the work, and not four times as much.
#[test]
fn twice_the_accents_cost_one_key_twice_the_work() {
    for script in Script::ALL {
        for key in [key_for('s'), press(BACKSPACE, 0)] {
            let [once, twice] = [1_000, 2_000].map(|accents| {
                let mut desk = Desk::new(script);
                let pile = "m".to_owned() + &"\u{301}".repeat(accents);
                desk.put(0, &pile).unwrap();
                desk.engine.given.set(0);
                desk.give(vec![key]);
                desk.engine.given.get()
            });
            assert!(once > 1_000, "{script:?}: {once}");
            assert!(twice <= 2 * once, "{script:?}: {once}, then {twice}");
        }
    }
}

#[test]
fn a_word_that_is_too_long_goes_on_in_the_next_line() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        desk.engine.drawn.clear();
        let word = "m".repeat(200);
        desk.put(0, &word).unwrap();
        let drawn = &desk.engine.drawn;
        let lines: Vec<usize> = drawn.iter().map(|(words, _, _)| words.len()).collect();
        assert_eq!(lines, [72, 72, 56], "{script:?}");
    }
}

/// 60 letters, a space, and a word of 12: together one letter too many for a line of 72. Without its
/// last letter, the word goes back to the line before, which has to be drawn again.
#[test]
fn a_word_that_fits_again_goes_back() {
    // Both scripts are tried to the end, so that a failure names each.
    let mut wrong = Vec::new();
    for (script, first) in [
        (Script::Plain, 600),
        (Script::Font, 600),
        (Script::Pretend, 38),
    ] {
        let mut desk = Desk::new(script);
        let words = "m".repeat(60) + " " + &"m".repeat(12);
        desk.put(0, &words).unwrap();
        assert_eq!(desk.cursor().unwrap().0, 1, "{script:?}");
        // Drawn after each letter. The second goes from that line itself, which is then drawn in any
        // case, and would hide that the first had left it out.
        for gone in 1..=2 {
            desk.backspace(1);
            let changed = desk.picture();
            desk.other(What::Size {
                width: 640,
                height: 480,
                scale: Scale::PLAIN,
            });
            if changed != desk.picture() {
                wrong.push((script, gone));
            }
        }
        assert_eq!(desk.cursor(), Some((0, first, first + 1)), "{script:?}");
    }
    assert!(wrong.is_empty(), "not drawn again: {wrong:?}");
}

/// A line that comes back at the top is drawn, and so is the one that changed. The others move
/// down.
#[test]
fn a_line_that_comes_back_moves_the_others_down() {
    for script in Script::ALL {
        for (all, expected) in [
            (100, &["a\n", "g"][..]),
            // A line is 26.4 pixels high, so nothing can move, and all seven are drawn.
            (110, &["a\n", "b\n", "c\n", "d\n", "e\n", "f\n", "g"]),
        ] {
            let size = (640 * i32::from(all) / 100, 340 * i32::from(all) / 100);
            let scale = Scale::new(all, 100).unwrap();
            let mut desk = Desk::with(script, size, scale, 64);
            desk.put(0, "a\nb\nc\nd\ne\nf\ng\n").unwrap();
            assert_eq!(desk.window.lines_above(desk.field), Ok(1));
            desk.engine.drawn.clear();
            desk.backspace(1);
            let drawn = desk.engine.drawn.iter().map(|line| line.0.as_str());
            assert_eq!(drawn.collect::<Vec<_>>(), expected, "{script:?} {all}");
            assert!(desk.same_drawn_anew(), "{script:?} {all}");
        }
    }
}

#[test]
fn every_word_is_whole_at_each_scale() {
    let (width, height) = (1_280, 800);
    for script in Script::ALL {
        let mut refused = Vec::new();
        for all in [100, 125, 150, 200] {
            for words in [100, 150, 200] {
                let scale = Scale::new(all, words).unwrap();
                let mut desk = Desk::with(script, (width, height), scale, 64);
                // The heading has 28 units, and letters are 64 pixels large at most. Both scales
                // can be too much where neither is alone.
                if 28 * u32::from(all) * u32::from(words) > 64 * 10_000 {
                    assert_eq!(desk.answers[0], Err(Refused::TooLarge), "{all} {words}");
                    assert!(desk.picture().iter().all(|pixel| *pixel == 0));
                    refused.push((all, words));
                    continue;
                }
                desk.window.status(desk.above, 0, true).unwrap();
                desk.window.status(desk.status, 1, true).unwrap();
                desk.engine.drawn.clear();
                desk.other(What::Size {
                    width,
                    height,
                    scale,
                });
                let nodes: Vec<Node<'_>> = desk.window.children().collect();
                let area = desk.window.root().place;
                let mut top = Length::ZERO;
                for node in &nodes {
                    let place = node.place;
                    assert!(place.top >= top, "one lies on the other");
                    top = place.bottom();
                    assert!(place.end() <= area.end() && place.bottom() <= area.bottom());
                    if node.role == Role::TextField {
                        continue;
                    }
                    let drawn = &desk.engine.drawn;
                    let inside = |line: &&(String, Place, Length)| {
                        line.1.top >= place.top && line.1.bottom() <= place.bottom()
                    };
                    let lines: Vec<_> = drawn.iter().filter(inside).collect();
                    let shown: String = lines.iter().map(|line| line.0.as_str()).collect();
                    assert_eq!(shown, node.name, "{script:?} {all} {words}");
                    // The place of its words, which is shorter than the label's.
                    assert!(lines.iter().all(|line| line.2 <= line.1.length));
                }
                assert_eq!(nodes.len(), 5);
            }
        }
        assert_eq!(refused, [(125, 200), (150, 200), (200, 150), (200, 200)]);
    }
}

#[test]
fn boxes_that_touch_still_touch() {
    for direction in [Direction::LeftToRight, Direction::RightToLeft] {
        for all in 100..=400 {
            let scale = Scale::new(all, 100).unwrap();
            let view = View::new(1_280, 800, scale, direction);
            let mut dice = Dice(u64::from(all));
            for _ in 0..100 {
                let mut some = |most| Length::parts(dice.below(most) as i32);
                let one = Place {
                    start: some(20_000),
                    top: some(20_000),
                    length: some(9_000),
                    height: some(9_000),
                };
                let beside = Place {
                    start: one.end(),
                    ..one
                };
                let below = Place {
                    top: one.bottom(),
                    ..one
                };
                let (one, beside) = (view.pixels(one), view.pixels(beside));
                let (first, second) = match direction {
                    Direction::LeftToRight => (one, beside),
                    Direction::RightToLeft => (beside, one),
                };
                assert_eq!(first.x + first.w, second.x, "{all}");
                assert_eq!(one.y + one.h, view.pixels(below).y, "{all}");
            }
            // A line of one unit is never gone.
            for start in 0..200 {
                let line = Place {
                    start: Length::parts(start),
                    length: Length::units(1),
                    ..Place::default()
                };
                assert!(view.pixels(line).w >= 1, "{all} {start}");
            }
        }
    }
}

#[test]
fn which_scales_there_are() {
    for (all, words, good) in [
        (100, 100, true),
        (400, 200, true),
        (99, 100, false),
        (401, 100, false),
        (100, 99, false),
        (100, 201, false),
        (0, 0, false),
    ] {
        assert_eq!(Scale::new(all, words).is_some(), good, "{all} {words}");
    }
}

#[test]
fn the_keyboard_is_shown_by_a_thicker_line_and_moves_no_word() {
    for script in Script::ALL {
        let mut desk = Desk::new(script);
        desk.keys("sun");
        // Down from the field's upper edge, in the middle of it.
        let edge = |desk: &Desk| [138, 139, 140, 141].map(|y| desk.pixel(320, y));
        assert_eq!(edge(&desk), [INK, INK, INK, GROUND]);
        let with = desk.picture();
        let (_, first, last) = desk.cursor().unwrap();
        desk.other(What::KeyboardLost);
        assert_eq!(edge(&desk), [QUIET_LINE, GROUND, GROUND, GROUND]);
        let without = desk.picture();
        for y in 146..146 + 264 {
            for x in 27..613 {
                let cursor = y < 146 + 24 && (first..=last).contains(&x);
                let at = y * 640 + x;
                assert!(cursor || with[at] == without[at], "{x} {y}");
            }
        }
    }
}

#[test]
fn a_picture_that_is_too_small_is_refused() {
    // The controls and one line of the field need 24 + 42 + 3 * 24 + 4 * 4 + 16 + 24 pixels.
    for (height, expected) in [(194, Ok(Answer::Used)), (193, Err(Refused::NoRoom))] {
        let desk = Desk::with(Script::Plain, (640, height), Scale::PLAIN, 64);
        assert_eq!(desk.answers[0], expected);
        let drawn = desk.picture().iter().any(|pixel| *pixel != 0);
        assert_eq!(drawn, expected.is_ok());
    }
}

/// A picture lower than 480 units has half the space around its controls, at each scale.
#[test]
fn a_low_picture_has_half_the_space() {
    for all in [100, 125, 200] {
        for (height, margin, gap) in [(480, 24, 8), (479, 12, 4), (400, 12, 4)] {
            let pixels = |units: i32| units * i32::from(all) / 100;
            let size = (pixels(640), pixels(height));
            let scale = Scale::new(all, 100).unwrap();
            let desk = Desk::with(Script::Plain, size, scale, 64);
            let area = desk.window.root().place;
            let places: Vec<Place> = desk.window.children().map(|node| node.place).collect();
            let (margin, gap) = (Length::units(margin), Length::units(gap));
            // A label's box is 8 units longer than its words at each end. So 4 stay free beside it
            // in a low picture.
            let beside = margin.minus(Length::units(8));
            assert!(beside >= Length::units(4));
            assert_eq!((places[0].start, places[0].top), (beside, margin));
            assert_eq!(places[0].end(), area.length.minus(beside));
            assert_eq!(places[1].top, places[0].bottom().plus(gap));
            // Below the field come a gap, the row for the status, and the margin.
            let below = gap.plus(Length::units(24)).plus(margin);
            assert_eq!(places[2].bottom(), area.height.minus(below));
        }
    }
}

// Events.

/// What came together is there at once, and nothing after it is.
#[test]
fn a_layer_says_whether_more_came_together() {
    let mut desk = Desk::new(Script::Plain);
    assert!(!desk.layer.more());
    // A key and its word, and a key alone.
    desk.layer.give(kept(vec![key_for('a'), press(TAB, 0)]));
    for expected in [true, true, false] {
        assert!(desk.layer.next().is_some());
        assert_eq!(desk.layer.more(), expected);
        // Asking changes nothing.
        assert_eq!(desk.layer.more(), expected);
    }
    assert!(desk.layer.next().is_none());

    // An accent that Backspace takes back gives no event, so nothing more is there.
    let (drawn, shown) = (kept(vec![0; 1]), kept(vec![0; 1]));
    let mut layer = MemoryLayer::new(drawn, shown, (1, 1), &WAITING).unwrap();
    layer.give(kept(vec![press(0x05, 0), press(BACKSPACE, 0)]));
    assert!(layer.next().is_some());
    assert!(!layer.more());
    assert!(layer.next().is_none());

    // The picture stays until the news that the screen is gone was taken.
    let gone = Event {
        time: 0,
        what: What::ScreenGone,
    };
    layer.give(kept(vec![Input::Other(gone)]));
    assert!(layer.more() && layer.picture().is_some());
    assert!(layer.next().is_some() && layer.picture().is_none());

    assert_eq!(layer.now(), 0);
    layer.set_clock(444);
    assert_eq!(layer.now(), 444);
}

#[test]
fn what_the_window_does_not_know_is_skipped() {
    let mut desk = Desk::new(Script::Plain);
    desk.keys("a");
    let before = (desk.tree(), desk.picture());
    desk.answers.clear();
    desk.other(What::PadIsOff);
    desk.other(What::KeyboardGained);
    desk.give(vec![press(ESCAPE, 0), press(TAB, 0), press(0x3A, 0)]);
    assert_eq!(desk.answers, [Ok(Answer::Skipped); 5]);
    assert!((desk.tree(), desk.picture()) == before);
}

#[test]
fn without_the_keyboard_or_the_screen_nothing_is_typed() {
    // Without the keyboard the field loses its cursor. Once the screen is gone, nothing is drawn.
    for (what, drawn) in [(What::KeyboardLost, true), (What::ScreenGone, false)] {
        let mut desk = Desk::new(Script::Plain);
        desk.keys("a");
        let typed = desk.picture();
        desk.other(what);
        assert_eq!(desk.picture() != typed, drawn, "{what:?}");
        let before = (desk.words(), desk.picture());
        desk.answers.clear();
        desk.keys("b");
        desk.backspace(1);
        assert_eq!(desk.answers, [Ok(Answer::Skipped); 3]);
        assert!((desk.words(), desk.picture()) == before);
    }
}

/// One key that waits, for what the US layout never does.
static WAITING: Layout = Layout {
    rows: &[
        Row {
            usage: 0x04,
            letter: true,
            layers: [Types::Words("e"); 4],
        },
        Row {
            usage: 0x05,
            letter: false,
            layers: [Types::Waits('´'); 4],
        },
    ],
    fits: &[Fit {
        waiting: '´',
        next: 'e',
        gives: 'é',
    }],
};

/// What the events of `input` are, in words.
fn events_of(layout: &'static Layout, input: Vec<Input>) -> Vec<String> {
    let (drawn, shown) = (kept(vec![0; 1]), kept(vec![0; 1]));
    let mut layer = MemoryLayer::new(drawn, shown, (1, 1), layout).unwrap();
    layer.give(kept(input));
    let mut events = Vec::new();
    while let Some(event) = layer.next() {
        events.push(match event.what {
            What::Key { key, keys_lost } => {
                let lost = if keys_lost { " after a loss" } else { "" };
                format!("{} key {:#x}{lost}", event.time, key.usage)
            }
            What::Words(words) => format!("{} words {}", event.time, words.as_str()),
            other => format!("{} {other:?}", event.time),
        });
    }
    events
}

fn at(time: u64, input: Input, keys_lost: bool) -> Input {
    match input {
        Input::Key { key, .. } => Input::Key {
            time,
            key,
            keys_lost,
        },
        Input::Other(event) => Input::Other(Event { time, ..event }),
    }
}

#[test]
fn a_key_comes_before_the_words_it_types() {
    // The kernel's mark for lost keys stands on whatever event comes next: a release too.
    let let_go = Input::Key {
        time: 0,
        key: Key {
            usage: 0x29,
            stroke: Stroke::Released,
            modifiers: 0,
        },
        keys_lost: true,
    };
    let input = vec![
        at(1, press(0x04, 0), false),
        at(2, press(NUM_LOCK, 0), false),
        at(3, press(0x59, 0), true),
        at(4, press(0x29, 0), false),
        at(5, let_go, true),
    ];
    let expected = [
        "1 key 0x4",
        "1 words a",
        "2 key 0x53",
        "3 key 0x59 after a loss",
        "3 PadIsOff",
        "4 key 0x29",
        "5 key 0x29 after a loss",
    ];
    assert_eq!(events_of(&US, input), expected);
}

#[test]
fn what_becomes_of_an_accent_that_waits() {
    let (letter, accent) = (press(0x04, 0), press(0x05, 0));
    let other = |what| Input::Other(Event { time: 0, what });
    let joined = ["0 key 0x5", "0 key 0x4", "0 words é"];
    assert_eq!(events_of(&WAITING, vec![accent, letter]), joined);
    // Esc takes it back, and nobody hears of that Esc.
    let input = vec![accent, press(ESCAPE, 0), letter];
    let alone = ["0 key 0x5", "0 key 0x4", "0 words e"];
    assert_eq!(events_of(&WAITING, input), alone);
    // It does not outlive the keyboard or the screen.
    for (what, name) in [
        (What::KeyboardLost, "0 KeyboardLost"),
        (What::ScreenGone, "0 ScreenGone"),
    ] {
        let expected = ["0 key 0x5", name, "0 key 0x4", "0 words e"];
        let input = vec![accent, other(what), letter];
        assert_eq!(events_of(&WAITING, input), expected);
    }
    // Where keys were lost, its letter may be one of them.
    let input = vec![accent, at(0, letter, true)];
    let expected = ["0 key 0x5", "0 key 0x4 after a loss", "0 words e"];
    assert_eq!(events_of(&WAITING, input), expected);
}

/// ADR-0024, its threats: no type that holds typed words can be printed for debugging. What counts
/// is what a type can tell: letters, their numbers, their keys, pixels, or a width.
#[test]
fn nothing_typed_can_be_printed() {
    let mut desk = Desk::new(Script::Font);
    desk.keys("sun");
    let node = desk.node();
    let words = "sun";
    let what = What::Words(words_of_the_key('s'));
    let key = key_for('s');
    let mut typing = Typing::new(&US);
    if let Input::Key { time, key, .. } = key {
        typing.key(time, key, false);
    }
    let caret = Caret {
        line: 0,
        along: Length::parts(22),
    };
    // A canvas that is cut to the box of one letter, 22 pixels wide.
    let mut pixels = [115; 80];
    let mut picture = Picture::new(&mut pixels, 40, 2).unwrap();
    let printed_picture = format!("{picture:?}");
    let view = View::new(40, 2, Scale::PLAIN, Direction::LeftToRight);
    let letter = Place {
        length: Length::units(22),
        ..view.whole()
    };
    let mut canvas = Canvas::new(&mut picture, view, view.whole());
    let printed = [
        printed_picture,
        format!("{:?}", canvas.cut_to(letter)),
        format!("{:?}", desk.window),
        format!("{node:?}"),
        format!("{:?}", node.value),
        format!("{:?}", Text::typed_in_lines(words)),
        format!("{:?}", replace(0, 0, words)),
        format!("{what:?}"),
        format!("{:?}", Event { time: 0, what }),
        format!("{key:?}"),
        format!("{typing:?}"),
        format!("{caret:?}"),
        format!("{:?}", desk.engine.real.as_ref().unwrap()),
        format!("{:?}", desk.layer),
        format!("{:?}", memory(1)),
    ];
    for text in printed {
        // The usage of S is 0x16, which is 22, as the two widths above are. The letter's own
        // number is 115.
        for typed in ["sun", "\"s\"", "115", "22"] {
            assert!(!text.contains(typed), "{text}");
        }
    }
}

/// Every public type of the crate, by its source files. Whoever adds one has to decide what it can
/// tell of a text. If it is anything, the test above gets it as well.
#[test]
fn every_public_type_was_judged_by_what_it_tells() {
    let print_nothing_typed = vec![
        "Action",
        "Canvas",
        "Caret",
        "Event",
        "FieldMemory",
        "FontEngine",
        "Input",
        "MemoryLayer",
        "Node",
        "Picture",
        "Text",
        "Typing",
        "Value",
        "What",
        "Window",
    ];
    // Boxes, the space around them, scales and states; counts of bytes; the program's own words; and
    // the probe's engine, which keeps nothing.
    let tell_nothing = vec![
        "Actions",
        "Answer",
        "Change",
        "Direction",
        "FieldKind",
        "Handle",
        "LabelKind",
        "Length",
        "Opaque",
        "Own",
        "Part",
        "Place",
        "Position",
        "Refused",
        "Role",
        "Scale",
        "Side",
        "Space",
        "States",
        "Turn",
        "View",
    ];
    let mut judged = [print_nothing_typed, tell_nothing].concat();
    judged.sort_unstable();
    assert_eq!(public_types(), judged);
}

/// The probe for the no-panic check gets through every entry point of a window: the status, three
/// events, the action, the lines above and the bytes are not refused, and there are three nodes.
#[test]
fn the_probe_goes_through_every_entry_point() {
    let size = What::Size {
        width: 640,
        height: 400,
        scale: Scale::PLAIN,
    };
    let typed = What::Words(words_of_the_key('s'));
    let events = [size, What::KeyboardGained, typed].map(|what| Event { time: 0, what });
    let memory = FieldMemory {
        words: kept(vec![0; 8]),
        lines: kept(vec![0; 9]),
    };
    let (drawn, shown) = (kept(vec![0; 256_000]), kept(vec![0; 256_000]));
    let mut layer = MemoryLayer::new(drawn, shown, (640, 400), &US).unwrap();
    let done = no_panic_probe(&events, memory, kept(vec![0; 64]), &mut layer);
    assert_eq!(done, Ok(10));
}

/// The probe of the engine with a font lays out two lines, draws them, and asks for the steps last.
#[test]
fn the_font_engines_probe_goes_through_every_call() {
    let mut engine = engine_of::<64>(&font_with(&[]));
    let view = View::new(80, 30, Scale::PLAIN, Direction::LeftToRight);
    let mut pixels = vec![GROUND; 80 * 30];
    let mut picture = Picture::new(&mut pixels, 80, 30).unwrap();
    let mut canvas = Canvas::new(&mut picture, view, view.whole());
    let lines = font_engine_probe(&mut engine, "sun\ntan", view.whole(), &mut canvas);
    assert_eq!(lines, 2);
    assert_eq!(engine.steps_since(), 0);
    assert!(pixels.contains(&INK));
}

/// The words of one key of the US layout.
fn words_of_the_key(character: char) -> intuence_keys::Words {
    let mut keyboard = intuence_keys::Keyboard::new(&US);
    let Input::Key { key, .. } = key_for(character) else {
        panic!("a key");
    };
    match keyboard.key(key) {
        intuence_keys::Typed::Words(words) => words,
        other => panic!("{other:?}"),
    }
}
