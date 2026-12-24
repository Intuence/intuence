//! A color drawn through shades of grey, which is how letters are drawn (ADR-0024 T4 step 9; TASKS
//! item 442).

use crate::{Rect, Surface, blend};

impl Surface<'_> {
    /// Draws `color` through `shades`, a picture in shades of grey (`sw` × `sh` bytes, row-major,
    /// tightly packed), at `(dx, dy)`, clipped: 0 leaves a pixel as it is, and 255 draws `color`
    /// over it as [`blend`] does. A pixel outside `shades` is skipped.
    pub fn blend_shades(&mut self, shades: &[u8], sw: i32, sh: i32, dx: i32, dy: i32, color: u32) {
        let Some((x0, y0, x1, y1)) = Rect::new(dx, dy, sw, sh).clip(self.width, self.height) else {
            return;
        };
        let place = |at: i32, start: i32| usize::try_from(at.checked_sub(start)?).ok();
        for y in y0..y1 {
            for x in x0..x1 {
                let shade = place(y, dy)
                    .zip(usize::try_from(sw).ok())
                    .and_then(|(row, width)| row.checked_mul(width))
                    .zip(place(x, dx))
                    .and_then(|(row, column)| row.checked_add(column))
                    .and_then(|index| shades.get(index));
                if let Some((&shade, under)) = shade.zip(self.get(x, y)) {
                    // The shade takes its part of the color's own alpha, to the nearest.
                    let alpha = ((color >> 24) * u32::from(shade) + 127) / 255;
                    self.set(x, y, blend((alpha << 24) | (color & 0x00FF_FFFF), under));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Surface, color};

    /// By figures worked out by hand.
    #[test]
    fn blend_shades_takes_part_of_the_color() {
        let mut buf = vec![color::BLACK; 5 * 3];
        // A stride wider than the surface: the fifth column is not part of it.
        let mut s = Surface::new(&mut buf, 4, 3, 5).unwrap();
        // Two rows of three. The first column falls left of the surface, the second row below it.
        s.blend_shades(&[255, 128, 255, 255, 255, 255], 3, 2, -1, 2, color::WHITE);
        assert_eq!(s.get(0, 2), Some(color::rgb(128, 128, 128)), "half");
        assert_eq!(s.get(1, 2), Some(color::WHITE), "all of it");
        assert_eq!(s.get(2, 2), Some(color::BLACK), "past the picture");
        assert_eq!(s.get(0, 1), Some(color::BLACK), "above it");
        // The color's own alpha counts too: 128 · 128 / 255 is 64 to the nearest.
        s.blend_shades(&[128], 1, 1, 3, 0, color::argb(128, 255, 255, 255));
        assert_eq!(s.get(3, 0), Some(color::rgb(64, 64, 64)));
        // Shade 0 leaves a pixel as it is, and so does a picture with fewer bytes than it says.
        s.blend_shades(&[0], 1, 1, 1, 2, color::rgb(9, 9, 9));
        s.blend_shades(&[], 4, 3, 0, 0, color::rgb(9, 9, 9));
        assert_eq!(s.get(1, 2), Some(color::WHITE));
        assert_eq!(s.get(0, 0), Some(color::BLACK));
        // Places and sizes at the ends of 32 bits draw nothing there, and stop nothing.
        s.blend_shades(&[255], i32::MAX, i32::MAX, i32::MIN, i32::MIN, color::WHITE);
        s.blend_shades(&[255], 1, 1, i32::MAX, i32::MAX, color::WHITE);
        assert_eq!(s.get(0, 0), Some(color::BLACK));
        assert_eq!(buf[4], color::BLACK, "the stride's own pixel");
    }

    /// The second row of a picture begins after the first row's bytes.
    #[test]
    fn blend_shades_reads_row_by_row() {
        let mut buf = vec![color::BLACK; 4];
        let mut s = Surface::new(&mut buf, 2, 2, 2).unwrap();
        s.blend_shades(&[0, 255, 255, 0], 2, 2, 0, 0, color::WHITE);
        assert_eq!(
            buf,
            [color::BLACK, color::WHITE, color::WHITE, color::BLACK]
        );
    }
}
