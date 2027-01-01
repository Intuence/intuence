//! A text field of many lines (ADR-0024 T7): its words, its lines, and which of them are in view.
//!
//! In this version the cursor stays at the end of the text, and words change there alone.

use core::fmt;

use crate::canvas::Canvas;
use crate::engine::{Caret, Engine, Position, Side, Text};
use crate::look;
use crate::own::Own;
use crate::reach::Reach;
use crate::units::{Length, Place};
use crate::window::Refused;

/// The memory of a field, which the program gives.
pub struct FieldMemory<'a, L> {
    /// How many bytes it has is how many the field's text can have.
    pub words: &'a mut [u8],
    /// At least one more line than `words` has bytes.
    pub lines: &'a mut [L],
}

/// Its name alone.
impl<L> fmt::Debug for FieldMemory<'_, L> {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("FieldMemory { .. }")
    }
}

/// What the picture shows of the field, as it was drawn last.
#[derive(Clone, Copy)]
enum Drawn {
    /// Nothing of it can stay.
    Nothing,
    Lines {
        /// The first line in view, and how many lines the text had.
        first: usize,
        count: usize,
        /// The first line that changed since then.
        changed: usize,
    },
}

pub(crate) struct Field<'a, L> {
    /// The label that names it, by its place among the window's controls.
    pub(crate) named_by: usize,
    pub(crate) help: Option<Own>,
    words: &'a mut [u8],
    length: usize,
    lines: &'a mut [L],
    count: usize,
    caret: Caret,
    /// The size of the letters, with the scale for words in it.
    size: Length,
    line_height: Length,
    /// The box that the lines are laid out in, and the one that their letters can reach into.
    inside: Reach,
    /// How many whole lines it holds.
    rows: usize,
    /// The first line in view.
    first: usize,
    drawn: Drawn,
}

/// What one change did: where, how many bytes went, and how many came.
pub(crate) struct Replaced {
    pub(crate) at: usize,
    pub(crate) went: usize,
    pub(crate) came: usize,
}

impl<'a, L: Clone + Default + PartialEq> Field<'a, L> {
    /// `None` if the memory does not fit together or holds more than the engine lays out.
    pub(crate) fn new(
        named_by: usize,
        help: Option<Own>,
        memory: FieldMemory<'a, L>,
        most_bytes: usize,
    ) -> Option<Self> {
        let FieldMemory { words, lines } = memory;
        if lines.len() <= words.len() || words.len() > most_bytes {
            return None;
        }
        words.fill(0);
        lines.fill(L::default());
        Some(Self {
            named_by,
            help,
            words,
            length: 0,
            lines,
            count: 0,
            caret: Caret::default(),
            size: look::TEXT,
            line_height: Length::ZERO,
            inside: Reach::of_a_field(Place::default()),
            rows: 0,
            first: 0,
            drawn: Drawn::Nothing,
        })
    }

    pub(crate) fn words(&self) -> &str {
        words_of(self.words, self.length)
    }

    /// How many bytes the words have.
    pub(crate) const fn bytes(&self) -> usize {
        self.length
    }

    /// The end of the text. After a line feed it belongs to the empty line that follows.
    pub(crate) fn cursor(&self) -> Position {
        let side = if self.words().ends_with('\n') {
            Side::After
        } else {
            Side::Before
        };
        Position {
            at: self.length,
            side,
        }
    }

    /// How many lines are out of view above the field.
    pub(crate) const fn lines_above(&self) -> usize {
        self.first
    }

    /// What Backspace would remove starts here.
    pub(crate) fn before_the_cursor<E: Engine>(&self, engine: &E) -> usize {
        engine.before(Text::typed_in_lines(self.words()), self.length)
    }

    /// The one way in which the words change: `words` come in place of those from `from` to `to`.
    /// All of it happens or none.
    pub(crate) fn replace<E: Engine<Line = L>>(
        &mut self,
        engine: &mut E,
        from: usize,
        to: usize,
        words: &str,
    ) -> Result<Replaced, Refused> {
        if from > to || to > self.length {
            return Err(Refused::OutsideTheText);
        }
        if to != self.length || !engine.can_treat(words) {
            return Err(Refused::NotSupported);
        }
        let from = engine.letter_start(Text::typed_in_lines(self.words()), from);
        let end = from.saturating_add(words.len());
        let old = self.length;
        let Some(room) = self.words.get_mut(from..end) else {
            return Err(Refused::Full);
        };
        for (to, byte) in room.iter_mut().zip(words.bytes()) {
            *to = byte;
        }
        // What went does not stay behind in the memory.
        if let Some(gone) = self.words.get_mut(end..old) {
            gone.fill(0);
        }
        self.length = end;
        self.lay_out(engine, from);
        Ok(Replaced {
            at: from,
            went: old.saturating_sub(from),
            came: words.len(),
        })
    }

    /// Gives the field its box and the size of its words. `false` if not even one line fits.
    pub(crate) fn arrange<E: Engine<Line = L>>(
        &mut self,
        engine: &mut E,
        place: Place,
        size: Length,
    ) -> bool {
        self.inside = Reach::of_a_field(place);
        self.size = size;
        self.line_height = engine.line_height(size);
        self.rows = self.inside.words.height.fits(self.line_height);
        self.forget_lines(0, self.count);
        self.count = 0;
        self.lay_out(engine, 0);
        self.redraw();
        self.rows > 0
    }

    /// Nothing that is drawn of it can stay.
    pub(crate) const fn redraw(&mut self) {
        self.drawn = Drawn::Nothing;
    }

    /// Whether the picture is behind.
    pub(crate) const fn is_stale(&self) -> bool {
        match self.drawn {
            Drawn::Nothing => true,
            Drawn::Lines { changed, .. } => changed != usize::MAX,
        }
    }

    /// Wipes the records of the lines from `first` up to `end`. How long the lines of a text were
    /// can tell what was in it, so nothing of a line that is gone stays in the memory.
    fn forget_lines(&mut self, first: usize, end: usize) {
        if let Some(gone) = self.lines.get_mut(first..end) {
            gone.fill(L::default());
        }
    }

    /// Lays out the paragraph that holds the byte `from`, and all after it. The lines before it
    /// stay as they are.
    fn lay_out<E: Engine<Line = L>>(&mut self, engine: &mut E, from: usize) {
        let words = words_of(self.words, self.length);
        let before = words.as_bytes().get(..from).unwrap_or(&[]);
        let line_feed = before.iter().rposition(|byte| *byte == b'\n');
        let paragraph = line_feed.map_or(0, |at| at.saturating_add(1));
        let old_lines = self.lines.get(..self.count).unwrap_or(&[]);
        let old_count = old_lines.len();
        let kept = old_lines.partition_point(|line| E::starts_at(line) < paragraph);
        // The line that holds the change looks different. So does each one whose record does: a
        // shorter word may now fit on the line before.
        let holds_it = old_lines.partition_point(|line| E::starts_at(line) <= from);
        let mut changed = holds_it.saturating_sub(1);
        let mut next = kept;
        let lines = &mut *self.lines;
        engine.lay_out(
            Text::typed_in_lines(words),
            paragraph,
            self.size,
            self.inside.words.length,
            &mut |line| {
                if let Some(record) = lines.get_mut(next) {
                    if next >= old_count || *record != line {
                        changed = changed.min(next);
                    }
                    *record = line;
                    next = next.saturating_add(1);
                }
            },
        );
        self.count = next;
        self.forget_lines(next, old_count);
        let position = self.cursor();
        self.caret = engine.find(
            Text::typed_in_lines(words_of(self.words, self.length)),
            self.size,
            self.lines.get(..self.count).unwrap_or(&[]),
            position,
        );
        self.first = first_in_view(self.first, self.caret.line, self.count, self.rows);
        if let Drawn::Lines { changed: first, .. } = &mut self.drawn {
            *first = changed.min(*first);
        }
    }

    /// Draws what changed, and says where. `keyboard`: whether the field has the keyboard.
    pub(crate) fn draw<E: Engine<Line = L>>(
        &mut self,
        engine: &mut E,
        place: Place,
        keyboard: bool,
        canvas: &mut Canvas<'_, '_>,
    ) -> Place {
        let all_rows = self.rows_place(0, self.rows);
        // Two stretches of rows at most, and most often the first is empty.
        let (changed, rows) = match self.drawn {
            Drawn::Nothing => {
                draw_frame(place, keyboard, canvas);
                (place, [0..0, 0..self.rows])
            }
            Drawn::Lines {
                first,
                count,
                changed,
            } => match (self.first.checked_sub(first), first.checked_sub(self.first)) {
                (Some(0), _) => {
                    let until = count.max(self.count).saturating_sub(first).min(self.rows);
                    let rows = changed.saturating_sub(first).min(until)..until;
                    (self.rows_place(rows.start, rows.end), [0..0, rows])
                }
                // Lines went out at the top: the rest moves up, and only what is new is drawn.
                (Some(up), _)
                    if up < self.rows && canvas.move_up(all_rows, self.line_height.times(up)) =>
                {
                    let new = self.rows.saturating_sub(up);
                    let first = changed.saturating_sub(self.first).min(new);
                    (all_rows, [0..0, first..self.rows])
                }
                // Lines came back at the top: the rest moves down. Those lines are drawn, and all
                // from the first one on that changed.
                (_, Some(down))
                    if down < self.rows
                        && canvas.move_down(all_rows, self.line_height.times(down)) =>
                {
                    let first = changed.saturating_sub(self.first);
                    (all_rows, [0..down, first.max(down)..self.rows])
                }
                _ => (all_rows, [0..0, 0..self.rows]),
            },
        };
        // Asked for once: that the bytes are characters is checked over the whole text each time.
        let text = Text::typed_in_lines(self.words());
        for row in rows.into_iter().flatten() {
            self.draw_row(engine, text, row, keyboard, canvas);
        }
        self.drawn = Drawn::Lines {
            first: self.first,
            count: self.count,
            changed: usize::MAX,
        };
        changed
    }

    /// Some of the rows, with the room at both ends that their letters can reach into.
    fn rows_place(&self, first: usize, end: usize) -> Place {
        let letters = self.inside.letters;
        Place {
            top: letters.top.plus(self.line_height.times(first)),
            height: self.line_height.times(end.saturating_sub(first)),
            ..letters
        }
    }

    /// One row: its line, and the cursor if it stands there. Nothing leaves the row, so a letter
    /// with a pile of marks can't paint over the line above it.
    fn draw_row<E: Engine<Line = L>>(
        &self,
        engine: &mut E,
        text: Text<'_>,
        row: usize,
        keyboard: bool,
        canvas: &mut Canvas<'_, '_>,
    ) {
        let place = self.rows_place(row, row.saturating_add(1));
        let mut canvas = canvas.cut_to(place);
        canvas.fill(place, look::GROUND);
        let place = Place {
            start: self.inside.words.start,
            length: self.inside.words.length,
            ..place
        };
        let number = self.first.saturating_add(row);
        let lines = self.lines.get(..self.count).unwrap_or(&[]);
        let Some(line) = lines.get(number) else {
            return;
        };
        engine.draw(text, self.size, line, place, look::INK, &mut canvas);
        if keyboard && self.caret.line == number {
            // Behind the spaces at a line's end, the cursor stays at the edge.
            let last = place.length.minus(look::CURSOR);
            let cursor = Place {
                start: place.start.plus(self.caret.along.min(last)),
                length: look::CURSOR,
                ..place
            };
            canvas.fill(cursor, look::INK);
        }
    }
}

/// The line around the field, thicker while it has the keyboard, and the ground inside it.
fn draw_frame(place: Place, keyboard: bool, canvas: &mut Canvas<'_, '_>) {
    let (line, colour) = if keyboard {
        (look::KEYBOARD_LINE, look::INK)
    } else {
        (look::LINE, look::QUIET_LINE)
    };
    canvas.fill(place, colour);
    canvas.fill(place.inside(line), look::GROUND);
}

/// The first `length` bytes of a field's memory. They are always whole characters, since every
/// change starts at a letter's edge and brings a string.
fn words_of(words: &[u8], length: usize) -> &str {
    let bytes = words.get(..length).unwrap_or(&[]);
    core::str::from_utf8(bytes).unwrap_or("")
}

/// Which line is the first in view, if `first` was until now: the line `with_cursor` is in view,
/// and no row at the end stays empty while lines are out of view above (ADR-0024 T7).
fn first_in_view(first: usize, with_cursor: usize, count: usize, rows: usize) -> usize {
    let lowest = with_cursor.saturating_add(1).saturating_sub(rows);
    let highest = count.saturating_sub(rows);
    first.max(lowest).min(with_cursor).min(highest)
}

#[cfg(test)]
mod tests {
    use super::{Field, FieldMemory, first_in_view};
    use crate::tests::Dice;
    use crate::tests::engines::{Line, Script, Toy};
    use crate::{Engine, Length, Place, Refused, Text};

    /// Thousands of random changes, beside a plain string that knows nothing of lines or memory.
    #[test]
    fn the_words_follow_a_plain_string() {
        const ROOM: usize = 64;
        let pieces = ["s", "u", "n", " ", "\n", "é", "€", "e\u{301}", "tan sun\n"];
        for script in Script::ALL {
            // Real letters take longer.
            let times = if script == Script::Font {
                2_000
            } else {
                50_000
            };
            let mut engine = Toy::new(script);
            let (mut words, mut lines) = ([0xFF; ROOM], vec![Line::default(); ROOM + 1]);
            let memory = FieldMemory {
                words: &mut words,
                lines: &mut lines,
            };
            let mut field = Field::new(0, None, memory, Toy::MOST_BYTES).unwrap();
            let place = Place {
                length: Length::units(16 + 80),
                height: Length::units(16 + 24 * 3),
                ..Place::default()
            };
            assert!(field.arrange(&mut engine, place, Length::units(16)));

            let mut plain = String::new();
            let mut dice = Dice(1);
            let mut refused = 0;
            for _ in 0..times {
                let brought: String = (0..dice.below(5))
                    .map(|_| pieces[dice.below(pieces.len())])
                    .collect();
                let from = plain.len() - dice.below(9).min(plain.len());
                // A place inside a letter is moved to the letter's start.
                let start = engine.letter_start(Text::typed_in_lines(&plain), from);
                let done = field.replace(&mut engine, from, plain.len(), &brought);
                if start + brought.len() > ROOM {
                    assert!(matches!(done, Err(Refused::Full)));
                    refused += 1;
                } else {
                    let done = done.unwrap();
                    let change = (done.at, done.went, done.came);
                    assert_eq!(change, (start, plain.len() - start, brought.len()));
                    plain.replace_range(start.., &brought);
                }
                assert_eq!(field.words(), plain);
                assert_eq!(field.cursor().at, plain.len());
                // What was removed is wiped.
                assert!(field.words[plain.len()..].iter().all(|byte| *byte == 0));

                // The lines are those of laying out the whole text at once.
                let mut whole = Vec::new();
                let (size, length) = (field.size, field.inside.words.length);
                let text = Text::typed_in_lines(&plain);
                engine.lay_out(text, 0, size, length, &mut |line| whole.push(line));
                assert_eq!(field.lines[..field.count], whole);
                // No record of a line that is gone stays behind.
                assert!(holds_no_more(&field));
            }
            let most = times * 49 / 50;
            assert!((times / 50..most).contains(&refused), "{refused}");
        }
    }

    fn holds_no_more(field: &Field<'_, Line>) -> bool {
        let rest = &field.lines[field.count..];
        rest.iter().all(|line| *line == Line::default())
    }

    /// In a longer box the same words have fewer lines. And whoever gives the memory may have used
    /// it before.
    #[test]
    fn a_new_box_and_a_new_field_leave_no_old_line() {
        let mut engine = Toy::new(Script::Plain);
        let mut used = Vec::new();
        let text = Text::typed_in_lines("tan\nsun\ntan sun");
        let (size, narrow) = (Length::units(16), Length::units(16 + 40));
        engine.lay_out(text, 0, size, narrow, &mut |line| used.push(line));
        let last = used.last().expect("a line").clone();
        assert!(last != Line::default());
        let (mut words, mut lines) = ([0xFF; 12], vec![last; 13]);
        let memory = FieldMemory {
            words: &mut words,
            lines: &mut lines,
        };
        let mut field = Field::new(0, None, memory, Toy::MOST_BYTES).unwrap();
        assert!(holds_no_more(&field));
        let mut counts = Vec::new();
        for length in [narrow, Length::units(16 + 200)] {
            let place = Place {
                length,
                height: Length::units(16 + 24 * 3),
                ..Place::default()
            };
            assert!(field.arrange(&mut engine, place, size));
            if field.words().is_empty() {
                field.replace(&mut engine, 0, 0, "tan sun tan").unwrap();
            }
            counts.push(field.count);
            assert!(holds_no_more(&field));
        }
        assert_eq!(counts, [3, 1]);
    }

    #[test]
    fn which_lines_are_in_view() {
        for (first, with_cursor, count, rows, expected) in [
            // All fit.
            (0, 0, 1, 3, 0),
            (0, 2, 3, 3, 0),
            // One too many: the first goes out. Two more: they follow.
            (0, 3, 4, 3, 1),
            (1, 5, 6, 3, 3),
            // Lines go: no row at the end stays empty.
            (3, 4, 5, 3, 2),
            (2, 2, 3, 3, 0),
            // The cursor is above what is in view, and then below it.
            (4, 1, 9, 3, 1),
            (1, 7, 9, 3, 5),
            // No room at all is no reason to stop.
            (0, 0, 1, 0, 0),
            (0, 0, 0, 0, 0),
        ] {
            let found = first_in_view(first, with_cursor, count, rows);
            assert_eq!(found, expected, "{first} {with_cursor} {count} {rows}");
        }
    }

    /// Every combination of small numbers, against the rule in its own words.
    #[test]
    fn the_rule_holds_for_all_small_fields() {
        for rows in 1..6 {
            for count in 1..9 {
                for with_cursor in 0..count {
                    for before in 0..9 {
                        let first = first_in_view(before, with_cursor, count, rows);
                        assert!((first..first + rows).contains(&with_cursor));
                        assert!(first == 0 || first + rows <= count);
                    }
                }
            }
        }
    }
}
