//! What a lent screen looks like, and how a picture gets onto it.

use intuence_rendering::Rect;

use crate::memory::Screen;

/// Bytes of a pixel, and of a word of the screen.
const PIXEL: u32 = 4;

/// The order of a pixel's colours on the screen (ADR-0021 G3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colours {
    /// Blue lies first, as in a program's own picture.
    BlueFirst,
    RedFirst,
}

/// What the kernel says of the screen.
#[derive(Clone, Copy, Debug)]
pub struct ReportedScreen {
    /// Pixels in a line.
    pub width: u32,
    /// Lines.
    pub height: u32,
    /// Bytes from the start of one line to the start of the next.
    pub stride: u32,
    /// Bytes to map.
    pub length: u64,
    /// `None` for an order that the program doesn't know. It never guesses.
    pub colours: Option<Colours>,
}

/// A screen that a program can draw on.
#[derive(Clone, Copy, Debug)]
pub struct Form {
    width: i32,
    height: i32,
    /// Words from the start of one line to the start of the next.
    line: usize,
    colours: Colours,
    bytes: u64,
    words: usize,
}

impl Form {
    /// `None` if a program can't draw on it, or if what the kernel says doesn't fit together.
    pub fn of(reported: &ReportedScreen) -> Option<Self> {
        let colours = reported.colours?;
        let line = reported.stride / PIXEL;
        let whole = reported.stride.is_multiple_of(PIXEL) && line >= reported.width;
        let shown = u64::from(reported.stride).checked_mul(u64::from(reported.height))?;
        if reported.width == 0 || reported.height == 0 || !whole || shown > reported.length {
            return None;
        }
        Some(Self {
            width: i32::try_from(reported.width).ok()?,
            height: i32::try_from(reported.height).ok()?,
            line: usize::try_from(line).ok()?,
            colours,
            bytes: reported.length,
            words: usize::try_from(reported.length.checked_div(u64::from(PIXEL))?).ok()?,
        })
    }

    pub const fn width(&self) -> i32 {
        self.width
    }

    pub const fn height(&self) -> i32 {
        self.height
    }

    /// How many bytes to map.
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// How many words [`Screen::new`] gets then.
    pub const fn words(&self) -> usize {
        self.words
    }
}

impl Screen {
    /// Copies the pixels of `changed` from `picture`, and no others. The picture has the screen's
    /// width and height, without a gap between its lines. The pixels reach the screen before any
    /// later store of this thread.
    pub fn show(&mut self, form: &Form, picture: &[u32], changed: Rect) {
        let right = changed.x.saturating_add(changed.w).min(form.width);
        let bottom = changed.y.saturating_add(changed.h).min(form.height);
        let (Ok(left), Ok(right), Ok(width)) = (
            usize::try_from(changed.x.max(0)),
            usize::try_from(right),
            usize::try_from(form.width),
        ) else {
            return;
        };
        // Whatever ends the loop, the fence comes after it: rows may have been written already.
        for y in changed.y.max(0)..bottom {
            let Ok(y) = usize::try_from(y) else {
                break;
            };
            let row = y.saturating_mul(width);
            let pixels = row.saturating_add(left)..row.saturating_add(right);
            let Some(pixels) = picture.get(pixels) else {
                break;
            };
            let first = y.saturating_mul(form.line).saturating_add(left);
            let colours = form.colours;
            self.write(first, pixels.iter().map(|pixel| in_order(*pixel, colours)));
        }
        self.fence();
    }
}

/// A pixel of a program's own picture, `0xXXRRGGBB`, with its colours in the screen's order.
const fn in_order(pixel: u32, colours: Colours) -> u32 {
    match colours {
        Colours::BlueFirst => pixel,
        Colours::RedFirst => {
            (pixel & 0xFF00_FF00) | ((pixel >> 16) & 0xFF) | ((pixel & 0xFF) << 16)
        }
    }
}
