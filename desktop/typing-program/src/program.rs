//! What the typing program does from its start to its end, apart from the kernel's own calls.
//!
//! **In this order:** it takes its memory, opens its font, asks what the screen is, maps it, and
//! builds its page. Then the rules of the page run on the lent screen until the end.
//!
//! **It asks for no memory while it runs.** All of it lies in the program's own data and is zero at
//! the start, so the program's file carries none of it.
//!
//! It never closes its screen or its keyboard, and it unmaps nothing. It gives back its exit code,
//! and the kernel takes the rest.
//!
//! The tests in `desktop/typing/tests/program.rs` compile this file too, with a stand-in for the
//! kernel.

use intuence_controls::{Direction, FieldMemory, FontEngine, Refused, Scale};
use intuence_font::Font;
use intuence_keys::US;
use intuence_lent_screen::{
    CallFailed, Form, GivenOnce, Kernel, LentLayer, LentScreen, ReportedScreen, Screen,
};
use intuence_typing_rules::{LINES, Memory, PAGE_BYTES, Page};
use intuence_typography::{DrawingRoom, Line, Room};

/// Esc ended it, or the kernel took the screen or the keyboard back.
pub(crate) const ENDED: u64 = 0;
/// Its start record lacks the screen, the keyboard or the program itself.
pub(crate) const NO_RECORD: u64 = 1;
/// The screen is not one that it can draw on.
pub(crate) const NO_SCREEN: u64 = 2;
/// A call failed, at the start or later.
pub(crate) const CALL_FAILED: u64 = 3;
/// It has no page: something in the program doesn't fit this screen, or its font is no good, or
/// its memory was given out already.
pub(crate) const NO_PAGE: u64 = 4;

/// The release's font, Noto Sans, as it was published (ADR-0024 T2 (h)). It is a part of the
/// program's file, so nobody has to find it when the program starts. Its licence is beside it,
/// and `docs/engineering/DATA_AND_FONT_INVENTORY.md` says where both came from.
pub(crate) const FONT: &[u8] =
    include_bytes!("../../../assets/fonts/noto-sans/NotoSans-Regular.ttf");

/// The pixels of the largest screen that it starts on, 1280 by 800 (ADR-0024 T10).
const PIXELS: usize = 1_280 * 800;

static PICTURE: GivenOnce<[u32; PIXELS]> = GivenOnce::new([0; PIXELS]);
static WORDS: GivenOnce<[u8; PAGE_BYTES]> = GivenOnce::new([0; PAGE_BYTES]);
static WORDS_LINES: GivenOnce<[Line; PAGE_BYTES + 1]> =
    GivenOnce::new([Line::EMPTY; PAGE_BYTES + 1]);
static LABEL_LINES: GivenOnce<[Line; LINES]> = GivenOnce::new([Line::EMPTY; LINES]);
static PLACES: GivenOnce<Room<PAGE_BYTES>> = GivenOnce::new(Room::EMPTY);
static DRAWING: GivenOnce<DrawingRoom> = GivenOnce::new(DrawingRoom::EMPTY);

/// The program's memory.
pub(crate) struct Store {
    /// The program's own picture.
    pub(crate) picture: &'static mut [u32],
    /// What somebody types.
    pub(crate) words: &'static mut [u8],
    /// Its lines.
    pub(crate) words_lines: &'static mut [Line],
    /// The lines of the label that is being drawn.
    pub(crate) label_lines: &'static mut [Line],
    /// Where the letters of a line stand.
    pub(crate) places: &'static mut Room<PAGE_BYTES>,
    /// The letter that is being drawn.
    pub(crate) drawing: &'static mut DrawingRoom,
}

impl Store {
    /// All of it, once.
    pub(crate) fn take() -> Option<Self> {
        Some(Self {
            picture: PICTURE.take()?,
            words: WORDS.take()?,
            words_lines: WORDS_LINES.take()?,
            label_lines: LABEL_LINES.take()?,
            places: PLACES.take()?,
            drawing: DRAWING.take()?,
        })
    }
}

/// The calls that the program makes once, before its page is there.
pub(crate) trait Start {
    /// The calls that it makes from then on.
    type Kernel: Kernel;

    /// What the kernel says of the screen.
    fn screen(&mut self) -> Result<ReportedScreen, CallFailed>;

    /// Maps the screen. It takes the start itself: the program maps nothing after this
    /// ([`Screen::new`]).
    fn map(self, form: &Form) -> Result<(Screen, Self::Kernel), CallFailed>;
}

/// The text engine with the program's font.
pub(crate) type TextEngine = FontEngine<'static, PAGE_BYTES>;
/// The program's page.
pub(crate) type TypingPage = Page<'static, TextEngine>;

/// Runs the program to its end, and gives its exit code. `rules` runs the page on the lent screen.
///
/// The code comes from the lent screen's own answer. To `rules`, a failed call looks like an end
/// that somebody asked for.
pub(crate) fn run<S: Start>(
    mut start: S,
    store: Option<Store>,
    font: &'static [u8],
    rules: impl FnOnce(
        &mut TypingPage,
        &mut TextEngine,
        &mut LentLayer<'static, S::Kernel>,
    ) -> Result<(), Refused>,
) -> u64 {
    let Some(store) = store else {
        return NO_PAGE;
    };
    let Ok(font) = Font::open(font) else {
        return NO_PAGE;
    };
    let Ok(reported) = start.screen() else {
        return CALL_FAILED;
    };
    let Some(form) = Form::of(&reported) else {
        return NO_SCREEN;
    };
    let Ok((screen, kernel)) = start.map(&form) else {
        return CALL_FAILED;
    };
    // It refuses a screen with more pixels than the picture has.
    let lent = LentScreen::new(kernel, screen, form, Scale::PLAIN, &US, store.picture);
    let Some(lent) = lent else {
        return NO_SCREEN;
    };

    let mut engine = TextEngine::new(font, store.places, store.drawing);
    let memory = Memory {
        field: FieldMemory {
            words: store.words,
            lines: store.words_lines,
        },
        lines: store.label_lines,
    };
    let Ok(mut page) = TypingPage::new(Direction::LeftToRight, memory) else {
        return NO_PAGE;
    };
    match lent.run(|layer| rules(&mut page, &mut engine, layer)) {
        Ok(Ok(())) => ENDED,
        Ok(Err(_)) => NO_PAGE,
        Err(CallFailed) => CALL_FAILED,
    }
}
