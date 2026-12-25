//! A baked picture of the living stage: its pixels, where they stand, and
//! the clear pixel all round it that keeps its neighbours out.
//!
//! The display packs pictures side by side in one large texture with no
//! gap, and blends the four nearest pixels wherever a picture is drawn
//! larger or smaller than it was painted. Along a picture's very edge two
//! of those four belong to whatever was packed beside it: a hairline of
//! another picture's colours down the edge of every tile (2.0's dark line
//! across the scene). So every picture carries an edge of its own to
//! blend with: a clear pixel where nothing goes on past it, or, for tiles
//! that meet, a pixel more of the same scene, shown cut to its square.

use super::living_stage::Draw;
use super::*;
use gpui::RenderImage;
use std::sync::Arc;

type Rect = (f32, f32, f32, f32);

/// One baked picture and where it stands: in stage pixels for what stands
/// on the stage, relative to an anchor for what moves (a person's feet, a
/// puff's middle).
#[derive(Clone)]
pub struct Sprite {
    pub image: Arc<RenderImage>,
    pub rect: Rect,
    /// The part of `rect` shown, for tiles that overlap their neighbours
    /// by a pixel.
    pub clip: Option<Rect>,
}

impl Sprite {
    /// A sprite of `pixmap`, whose top-left is the stage point `origin` at
    /// `scale` device pixels a stage pixel, cut to what it paints with a
    /// clear pixel round it. Nothing if it paints nothing.
    pub(crate) fn cropped(pixmap: sk::Pixmap, origin: (f32, f32), scale: f32) -> Option<Self> {
        let (pixmap, (dx, dy)) = crop(pixmap)?;
        Some(Self::whole(
            pixmap,
            (origin.0 + dx as f32 / scale, origin.1 + dy as f32 / scale),
            scale,
        ))
    }

    /// The same for a tile painted with a pixel more all round it: shown
    /// cut to its own square, `clip`, so tiles that meet share one edge.
    pub(super) fn tile(
        pixmap: sk::Pixmap,
        origin: (f32, f32),
        scale: f32,
        clip: Rect,
    ) -> Option<Self> {
        let mut sprite = Self::cropped(pixmap, origin, scale)?;
        sprite.clip = Some(clip);
        Some(sprite)
    }

    /// All of `pixmap` as it is: for a picture with an edge of its own
    /// already, or one whose edges are never shown.
    pub(super) fn whole(pixmap: sk::Pixmap, origin: (f32, f32), scale: f32) -> Self {
        let rect = (
            origin.0,
            origin.1,
            pixmap.width() as f32 / scale,
            pixmap.height() as f32 / scale,
        );
        Self {
            image: painter::image_of(pixmap),
            rect,
            clip: None,
        }
    }

    /// It stretched so the part of it shown fills `full`.
    pub(super) fn filling(&self, full: Rect) -> Draw {
        let (x, y, w, h) = self.clip.unwrap_or(self.rect);
        let (kx, ky) = (full.2 / w.max(0.01), full.3 / h.max(0.01));
        let rect = (
            full.0 + (self.rect.0 - x) * kx,
            full.1 + (self.rect.1 - y) * ky,
            self.rect.2 * kx,
            self.rect.3 * ky,
        );
        Draw::image(self.image.clone(), rect, Some(full))
    }

    /// Its pixels' size in memory, straight BGRA.
    pub fn bytes(&self) -> usize {
        let size = self.image.size(0);
        (size.width.0.max(0) as usize) * (size.height.0.max(0) as usize) * 4
    }
}

/// The pixmap cut to the box of what it paints with a clear pixel all
/// round, and where that box began (its clear edge at -1 when it painted
/// right up to its own).
pub(super) fn crop(pixmap: sk::Pixmap) -> Option<(sk::Pixmap, (i32, i32))> {
    let (w, h) = (pixmap.width() as usize, pixmap.height() as usize);
    let data = pixmap.data();
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for y in 0..h {
        let row = &data[y * w * 4..(y + 1) * w * 4];
        let mut any = false;
        for (x, pixel) in row.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 1 {
                x0 = x0.min(x);
                x1 = x1.max(x + 1);
                any = true;
            }
        }
        if any {
            y0 = y0.min(y);
            y1 = y + 1;
        }
    }
    if x0 >= x1 || y0 >= y1 {
        return None;
    }
    let (cw, ch) = (x1 - x0, y1 - y0);
    let mut out = sk::Pixmap::new(cw as u32 + 2, ch as u32 + 2)?;
    let wide = (cw + 2) * 4;
    for (y, row) in out.data_mut().chunks_exact_mut(wide).enumerate() {
        if y == 0 || y > ch {
            continue;
        }
        let from = ((y0 + y - 1) * w + x0) * 4;
        row[4..4 + cw * 4].copy_from_slice(&data[from..from + cw * 4]);
    }
    Some((out, (x0 as i32 - 1, y0 as i32 - 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture painted right up to its edges is given a clear pixel all
    /// round, and stands where it stood.
    #[test]
    fn every_cropped_picture_has_a_clear_edge() {
        let mut pixmap = sk::Pixmap::new(6, 4).expect("a pixmap");
        pixmap.fill(sk::Color::from_rgba8(200, 40, 10, 255));
        let (cut, at) = crop(pixmap).expect("it paints something");
        assert_eq!((cut.width(), cut.height(), at), (8, 6, (-1, -1)));
        for y in 0..6 {
            for x in 0..8 {
                let inside = (1..7).contains(&x) && (1..5).contains(&y);
                let alpha = cut.pixel(x, y).expect("a pixel").alpha();
                assert_eq!(alpha, if inside { 255 } else { 0 }, "at {x},{y}");
            }
        }
    }
}
