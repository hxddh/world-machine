//! Strokes and pictures onto the window: the harbour's moving parts with
//! the GPU, every frame; what stands still once, on the CPU, as an image.

use gpui::{
    linear_color_stop, linear_gradient, point, px, size, App, Background, Bounds, Context, Corners,
    PathBuilder, PathStyle, Pixels, Point, RenderImage, Rgba, StrokeOptions, Window,
};
use harbour::cast::{HIGH, WIDE};
use harbour_art::Season;
use std::collections::HashMap;
use std::sync::Arc;
use world_machine_desktop::album::Picture;
use world_paint::raster::{draw, Pixmap};
use world_paint::{Colour, Op, Paint, Path, Pen, Seg};

/// How the harbour sits in the window: all of it, as large as it goes,
/// with more shore at the sides or more sky and sea where there is room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub scale: f32,
    /// The harbour's own coordinates at the window's corners.
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub foot: f32,
}

impl Fit {
    pub fn new(width: f32, height: f32) -> Self {
        let scale = (width / WIDE).min(height / HIGH).max(0.05);
        let (wide, high) = (width / scale, height / scale);
        let left = (WIDE - wide) / 2.0;
        // Spare height is mostly sky.
        let top = (HIGH - high) * 0.7;
        Self {
            scale,
            left,
            top,
            right: left + wide,
            foot: top + high,
        }
    }

    /// The same window looking at less of the harbour, `zoom` times as near,
    /// as much around `about` as there is.
    pub fn closer(&self, zoom: f32, about: (f32, f32)) -> Self {
        let (wide, high) = (
            (self.right - self.left) / zoom,
            (self.foot - self.top) / zoom,
        );
        // Heads and what they say want more room than feet.
        // At no nearer there is no play at all, and rounding must not matter.
        let left = (about.0 - wide / 2.0).min(self.right - wide).max(self.left);
        let top = (about.1 - high * 0.55).min(self.foot - high).max(self.top);
        Self {
            scale: self.scale * zoom,
            left,
            top,
            right: left + wide,
            foot: top + high,
        }
    }

    pub fn on_screen(&self, (x, y): (f32, f32)) -> Point<Pixels> {
        point(
            px((x - self.left) * self.scale),
            px((y - self.top) * self.scale),
        )
    }

    pub fn in_harbour(&self, at: Point<Pixels>) -> (f32, f32) {
        (
            f32::from(at.x) / self.scale + self.left,
            f32::from(at.y) / self.scale + self.top,
        )
    }
}

fn ink(colour: Colour) -> Rgba {
    Rgba {
        r: colour.r,
        g: colour.g,
        b: colour.b,
        a: colour.a,
    }
}

fn filling(paint: Paint) -> Background {
    match paint {
        Paint::Flat(colour) => ink(colour).into(),
        Paint::Run { from, to, way } => {
            // Clockwise from straight up.
            let angle = way.0.atan2(-way.1).to_degrees();
            linear_gradient(
                angle,
                linear_color_stop(ink(from), 0.0),
                linear_color_stop(ink(to), 1.0),
            )
        }
    }
}

/// Paints `ops` where `fit` puts them.
pub fn paint(
    ops: &[Op],
    fit: Fit,
    origin: Point<Pixels>,
    glows: &mut Glows,
    window: &mut Window,
    cx: &mut App,
) {
    let at = |place| fit.on_screen(place) + origin;
    let trace = |path: &Path, style: PathStyle| {
        let mut made = PathBuilder::default().with_style(style);
        for seg in &path.0 {
            match *seg {
                Seg::Move(to) => made.move_to(at(to)),
                Seg::Line(to) => made.line_to(at(to)),
                Seg::Curve(a, b, to) => made.cubic_bezier_to(at(to), at(a), at(b)),
                Seg::Close => made.close(),
            }
        }
        made.build().ok()
    };
    let seen = |(left, top, right, foot): (f32, f32, f32, f32)| {
        right > fit.left && left < fit.right && foot > fit.top && top < fit.foot
    };
    for op in ops {
        match op {
            Op::Fill { path, paint } => {
                if !seen(path.bounds()) {
                    continue;
                }
                let style = PathStyle::Fill(
                    gpui::FillOptions::default().with_fill_rule(gpui::FillRule::NonZero),
                );
                if let Some(path) = trace(path, style) {
                    window.paint_path(path, filling(*paint));
                }
            }
            Op::Stroke {
                path,
                width,
                colour,
            } => {
                if !seen(path.bounds()) {
                    continue;
                }
                let options = StrokeOptions::default()
                    .with_line_width((width * fit.scale).max(0.4))
                    .with_line_cap(lyon_tessellation::LineCap::Round)
                    .with_line_join(lyon_tessellation::LineJoin::Round);
                if let Some(path) = trace(path, PathStyle::Stroke(options)) {
                    window.paint_path(path, ink(*colour));
                }
            }
            Op::Glow { x, y, r, colour } => {
                if seen((x - r, y - r, x + r, y + r)) {
                    let across = px(r * 2.0 * fit.scale);
                    let bounds = Bounds::new(at((x - r, y - r)), size(across, across));
                    let image = glows.of(*colour, window, cx);
                    let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
                }
            }
            Op::Text { .. } => {}
        }
    }
}

/// Round lights, by colour: each is painted once and stretched.
#[derive(Default)]
pub struct Glows(HashMap<[u8; 4], Arc<RenderImage>>);

impl Glows {
    fn of(&mut self, colour: Colour, window: &mut Window, cx: &mut App) -> Arc<RenderImage> {
        // Sixteen strengths are enough for a light that flickers.
        let at = |value: f32| (value.clamp(0.0, 1.0) * 255.0) as u8;
        let key = [
            at(colour.r),
            at(colour.g),
            at(colour.b),
            at((colour.a * 16.0).ceil() / 16.0),
        ];
        if self.0.len() > 160 {
            for (_, old) in self.0.drain() {
                cx.drop_image(old, Some(window));
            }
        }
        self.0
            .entry(key)
            .or_insert_with(|| {
                let glow = Op::Glow {
                    x: 0.0,
                    y: 0.0,
                    r: 1.0,
                    colour: Colour {
                        a: f32::from(key[3]) / 255.0,
                        ..colour
                    },
                };
                image(draw(&[glow], 96, 96, 48.0, (-1.0, -1.0)))
            })
            .clone()
    }
}

/// A sheet as the window takes a picture: blue first, and not multiplied
/// by how solid it is.
pub fn image(sheet: Pixmap) -> Arc<RenderImage> {
    let (width, height) = (sheet.width(), sheet.height());
    let mut bytes = sheet.take();
    for dot in bytes.as_chunks_mut::<4>().0 {
        let alpha = u32::from(dot[3]);
        if alpha != 255 && alpha != 0 {
            for part in &mut dot[..3] {
                *part = (u32::from(*part) * 255 / alpha).min(255) as u8;
            }
        }
        dot.swap(0, 2);
    }
    let buffer = image::RgbaImage::from_raw(width, height, bytes).expect("four bytes to a dot");
    Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
}

/// The place itself, which stands still: by day, and by night over it.
#[derive(Default)]
pub struct Backdrop {
    shown: Option<(Key, [Arc<RenderImage>; 2])>,
    making: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Key {
    season: Season,
    fit: Fit,
    dots: f32,
}

impl Backdrop {
    /// The two pictures, and has them painted again, away from the window,
    /// when the season or the window's size is another.
    pub fn of<V: 'static>(
        &mut self,
        season: Season,
        fit: Fit,
        find: fn(&mut V) -> &mut Backdrop,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Option<(Fit, [Arc<RenderImage>; 2])> {
        let key = Key {
            season,
            fit,
            dots: window.scale_factor(),
        };
        if self.shown.as_ref().is_none_or(|(shown, _)| *shown != key) && !self.making {
            self.making = true;
            let made = cx.background_executor().spawn(async move { bake(key) });
            cx.spawn_in(window, async move |view, cx| {
                let made = made.await;
                let _ = view.update_in(cx, |view, window, cx| {
                    let backdrop = find(view);
                    backdrop.making = false;
                    if let Some((_, old)) = backdrop.shown.replace((key, made)) {
                        for image in old {
                            cx.drop_image(image, Some(window));
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        self.shown
            .as_ref()
            .map(|(key, images)| (key.fit, images.clone()))
    }

    pub fn ready(&self) -> bool {
        self.shown.is_some()
    }
}

fn bake(key: Key) -> [Arc<RenderImage>; 2] {
    let Key { season, fit, dots } = key;
    let k = fit.scale * dots;
    let (wide, high) = (
        ((fit.right - fit.left) * k).round() as u32,
        ((fit.foot - fit.top) * k).round() as u32,
    );
    let one = |night: bool| {
        let mut pen = Pen::new();
        harbour_art::place(
            &mut pen,
            season,
            night,
            fit.left.min(-60.0),
            fit.right.max(WIDE + 60.0),
            fit.top.min(0.0),
            fit.foot.max(HIGH),
        );
        image(draw(&pen.ops, wide, high, k, (fit.left, fit.top)))
    };
    std::thread::scope(|scope| {
        let night = scope.spawn(|| one(true));
        [one(false), night.join().expect("painting does not fail")]
    })
}

/// The album's pictures, painted away from the window when they are first
/// wanted and let go when many others have been wanted since.
#[derive(Default)]
pub struct Photos {
    kept: Vec<Kept>,
}

/// A picture, its size in dots, and it painted, once it is.
type Kept = (Picture, (u32, u32), Option<Arc<RenderImage>>);

const KEPT: usize = 48;

impl Photos {
    pub fn of<V: 'static>(
        &mut self,
        picture: Picture,
        dots: (u32, u32),
        find: fn(&mut V) -> &mut Photos,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Option<Arc<RenderImage>> {
        let same = |kept: &Kept| kept.0 == picture && kept.1 == dots;
        if let Some(at) = self.kept.iter().position(same) {
            // The last asked for is the last let go.
            let kept = self.kept.remove(at);
            let image = kept.2.clone();
            self.kept.push(kept);
            return image;
        }
        self.kept.push((picture.clone(), dots, None));
        while self.kept.len() > KEPT {
            if let (_, _, Some(old)) = self.kept.remove(0) {
                cx.drop_image(old, Some(window));
            }
        }
        let wanted = picture.clone();
        let made = cx
            .background_executor()
            .spawn(async move { image(wanted.paint(dots.0, dots.1)) });
        cx.spawn_in(window, async move |view, cx| {
            let made = made.await;
            let _ = view.update(cx, |view, cx| {
                let photos = find(view);
                if let Some(kept) = photos
                    .kept
                    .iter_mut()
                    .find(|kept| kept.0 == picture && kept.1 == dots)
                {
                    kept.2 = Some(made);
                    cx.notify();
                }
            });
        })
        .detach();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_harbour_is_in_any_window() {
        for (width, height) in [(1280.0, 800.0), (900.0, 900.0), (2200.0, 700.0)] {
            let fit = Fit::new(width, height);
            for corner in [(0.0, 0.0), (WIDE, HIGH)] {
                let at = fit.on_screen(corner);
                assert!(f32::from(at.x) > -0.5 && f32::from(at.x) < width + 0.5);
                assert!(f32::from(at.y) > -0.5 && f32::from(at.y) < height + 0.5);
                let back = fit.in_harbour(at);
                assert!((back.0 - corner.0).abs() < 0.1 && (back.1 - corner.1).abs() < 0.1);
                // However near, nothing beyond the window's edge is shown.
                let near = fit.closer(1.75, corner);
                assert!(near.left >= fit.left - 0.1 && near.right <= fit.right + 0.1);
                assert!(near.top >= fit.top - 0.1 && near.foot <= fit.foot + 0.1);
                let same = fit.closer(1.0, corner);
                assert!((same.left - fit.left).abs() < 0.1 && (same.top - fit.top).abs() < 0.1);
            }
        }
        // Any size a window can be dragged to.
        for width in (760..2600).step_by(7) {
            for height in [500.0, 777.0, 1131.0] {
                Fit::new(width as f32, height).closer(1.0, (0.0, 0.0));
            }
        }
    }
}
