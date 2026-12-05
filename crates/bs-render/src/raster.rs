//! Dependency-free software rasterizer: RGBA framebuffer, clip stack, AA SDF
//! rounded rectangles, drop shadows, crisp scaled 5x7 glyph rendering, PPM (P6)
//! encoding, and incremental dirty-rect repainting.

use crate::font::{glyph_bitmap, GLYPH_H, GLYPH_W};
use crate::layout::Rect;
use crate::paint::{Color, PaintOp};

/// An in-memory RGBA image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA, 4 bytes/px, length = width*height*4.
    pub pixels: Vec<u8>,
}

impl Image {
    pub fn new(width: u32, height: u32, clear: Color) -> Self {
        let mut img = Image {
            width,
            height,
            pixels: vec![0u8; (width * height * 4) as usize],
        };
        img.clear(clear);
        img
    }

    pub fn clear(&mut self, c: Color) {
        for px in self.pixels.as_chunks_mut::<4>().0 {
            px[0] = to8(c.r);
            px[1] = to8(c.g);
            px[2] = to8(c.b);
            px[3] = to8(c.a);
        }
    }

    /// Source-over alpha blend a single pixel.
    pub fn blend(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || c.a <= 0.0 {
            return;
        }
        let i = ((y as u32 * self.width + x as u32) * 4) as usize;
        let sa = c.a.clamp(0.0, 1.0);
        let da = self.pixels[i + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        let blend_ch = |s: f32, d: u8| -> u8 {
            if out_a <= 0.0 {
                return 0;
            }
            let d = d as f32 / 255.0;
            to8((s * sa + d * da * (1.0 - sa)) / out_a)
        };
        let (dr, dg, db) = (self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]);
        self.pixels[i] = blend_ch(c.r, dr);
        self.pixels[i + 1] = blend_ch(c.g, dg);
        self.pixels[i + 2] = blend_ch(c.b, db);
        self.pixels[i + 3] = to8(out_a);
    }

    pub fn fill_rect(&mut self, r: Rect, c: Color) {
        self.fill_rect_clipped(r, c, None);
    }

    pub fn fill_rect_clipped(&mut self, r: Rect, c: Color, clip: Option<Rect>) -> usize {
        let bounded = match clip {
            Some(cl) => match r.intersect(&cl) {
                Some(b) => b,
                None => return 0,
            },
            None => r,
        };
        let x0 = bounded.x.floor().max(0.0) as i32;
        let y0 = bounded.y.floor().max(0.0) as i32;
        let x1 = (bounded.x + bounded.w).ceil().min(self.width as f32) as i32;
        let y1 = (bounded.y + bounded.h).ceil().min(self.height as f32) as i32;
        let mut count = 0usize;
        for y in y0..y1 {
            for x in x0..x1 {
                self.blend(x, y, c);
                count += 1;
            }
        }
        count
    }

    pub fn stroke_rect(&mut self, r: Rect, c: Color, width: f32) {
        let w = width.max(1.0);
        self.fill_rect(Rect::new(r.x, r.y, r.w, w), c);
        self.fill_rect(Rect::new(r.x, r.y + r.h - w, r.w, w), c);
        self.fill_rect(Rect::new(r.x, r.y, w, r.h), c);
        self.fill_rect(Rect::new(r.x + r.w - w, r.y, w, r.h), c);
    }

    pub fn fill_rounded_rect(
        &mut self,
        r: Rect,
        radius: f32,
        c: Color,
        clip: Option<Rect>,
    ) -> usize {
        let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
        if rad <= 0.5 {
            return self.fill_rect_clipped(r, c, clip);
        }
        let bounded = match clip {
            Some(cl) => match r.intersect(&cl) {
                Some(b) => b,
                None => return 0,
            },
            None => r,
        };
        let x0 = bounded.x.floor().max(0.0) as i32;
        let y0 = bounded.y.floor().max(0.0) as i32;
        let x1 = (bounded.x + bounded.w).ceil().min(self.width as f32) as i32;
        let y1 = (bounded.y + bounded.h).ceil().min(self.height as f32) as i32;
        let cx = r.x + r.w * 0.5;
        let cy = r.y + r.h * 0.5;
        let bx = (r.w * 0.5 - rad).max(0.0);
        let by = (r.h * 0.5 - rad).max(0.0);
        let mut touched = 0usize;
        for py in y0..y1 {
            for px in x0..x1 {
                let qx = (px as f32 + 0.5 - cx).abs() - bx;
                let qy = (py as f32 + 0.5 - cy).abs() - by;
                let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                if cov > 0.0 {
                    let mut col = c;
                    col.a *= cov;
                    self.blend(px, py, col);
                    touched += 1;
                }
            }
        }
        touched
    }

    pub fn stroke_rounded_rect(
        &mut self,
        r: Rect,
        radius: f32,
        c: Color,
        width: f32,
        clip: Option<Rect>,
    ) -> usize {
        let rad = radius.min(r.w * 0.5).min(r.h * 0.5).max(0.0);
        let w = width.max(1.0);
        let bounded = match clip {
            Some(cl) => match r.intersect(&cl) {
                Some(b) => b,
                None => return 0,
            },
            None => r,
        };
        let x0 = bounded.x.floor().max(0.0) as i32;
        let y0 = bounded.y.floor().max(0.0) as i32;
        let x1 = (bounded.x + bounded.w).ceil().min(self.width as f32) as i32;
        let y1 = (bounded.y + bounded.h).ceil().min(self.height as f32) as i32;
        let cx = r.x + r.w * 0.5;
        let cy = r.y + r.h * 0.5;
        let bx = (r.w * 0.5 - rad).max(0.0);
        let by = (r.h * 0.5 - rad).max(0.0);
        let mut touched = 0usize;
        for py in y0..y1 {
            for px in x0..x1 {
                let qx = (px as f32 + 0.5 - cx).abs() - bx;
                let qy = (py as f32 + 0.5 - cy).abs() - by;
                let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad;
                if dist <= 0.5 && dist >= -w - 0.5 {
                    let outer = (0.5 - dist).clamp(0.0, 1.0);
                    let inner = (dist + w + 0.5).clamp(0.0, 1.0);
                    let cov = outer.min(inner);
                    if cov > 0.0 {
                        let mut col = c;
                        col.a *= cov;
                        self.blend(px, py, col);
                        touched += 1;
                    }
                }
            }
        }
        touched
    }

    pub fn draw_text(
        &mut self,
        x: f32,
        y: f32,
        text: &str,
        color: Color,
        size: f32,
        clip: Option<Rect>,
    ) -> usize {
        let scale = (size / 7.0).round().max(1.0) as i32;
        let char_adv = ((GLYPH_W as i32) + 1) * scale;
        let line_h = ((GLYPH_H as i32) + 2) * scale;
        let mut pen_y = y.round() as i32;
        let mut touched = 0usize;

        for line in text.lines() {
            let mut pen_x = x.round() as i32;
            for ch in line.chars() {
                let rows = glyph_bitmap(ch);
                for (ry, &mask) in rows.iter().enumerate() {
                    for rx in 0..GLYPH_W {
                        if (mask & (1 << (GLYPH_W - 1 - rx))) != 0 {
                            let gx = pen_x + (rx as i32) * scale;
                            let gy = pen_y + (ry as i32) * scale;
                            for sy in 0..scale {
                                for sx in 0..scale {
                                    let px = gx + sx;
                                    let py = gy + sy;
                                    if clip.is_none_or(|cl| cl.contains(px as f32, py as f32)) {
                                        self.blend(px, py, color);
                                        touched += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                pen_x += char_adv;
            }
            pen_y += line_h;
        }
        touched
    }

    /// Encode as binary PPM (P6). Alpha is composited over `bg`.
    pub fn to_ppm(&self, bg: Color) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        for px in self.pixels.as_chunks::<4>().0 {
            let a = px[3] as f32 / 255.0;
            let blend = |s: u8, b: f32| -> u8 { to8((s as f32 / 255.0) * a + b * (1.0 - a)) };
            out.push(blend(px[0], bg.r));
            out.push(blend(px[1], bg.g));
            out.push(blend(px[2], bg.b));
        }
        out
    }
}

/// Telemetry from [`rasterize_dirty_with_stats`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RasterDirtyStats {
    pub pixels_touched: usize,
    pub ops_evaluated: usize,
    pub ops_culled: usize,
}

/// Conservative bounding box for spatial display-list culling.
pub fn paint_op_bounds(op: &PaintOp) -> Option<Rect> {
    match op {
        PaintOp::FillRect { rect, .. }
        | PaintOp::StrokeRect { rect, .. }
        | PaintOp::FillRoundedRect { rect, .. }
        | PaintOp::StrokeRoundedRect { rect, .. } => Some(*rect),
        PaintOp::BoxShadow {
            rect,
            offset_x,
            offset_y,
            blur,
            ..
        } => Some(Rect::new(
            rect.x + *offset_x - *blur - 1.0,
            rect.y + *offset_y - *blur - 1.0,
            rect.w + 2.0 * (*blur + 1.0),
            rect.h + 2.0 * (*blur + 1.0),
        )),
        PaintOp::Text {
            x, y, text, size, ..
        } => {
            let scale = (*size / 7.0).round().max(1.0);
            let char_adv = ((GLYPH_W as f32) + 1.0) * scale;
            let line_h = ((GLYPH_H as f32) + 2.0) * scale;
            let mut max_cols = 0usize;
            let mut lines = 0usize;
            for line in text.lines() {
                lines += 1;
                max_cols = max_cols.max(line.chars().count());
            }
            if lines == 0 {
                lines = 1;
            }
            Some(Rect::new(
                *x,
                *y,
                (max_cols as f32 * char_adv).max(1.0),
                lines as f32 * line_h,
            ))
        }
        PaintOp::PushClip(_) | PaintOp::PopClip => None,
    }
}

/// Rasterize an entire display list into an `Image`.
pub fn rasterize(ops: &[PaintOp], width: u32, height: u32, clear: Color) -> Image {
    let mut img = Image::new(width, height, clear);
    let mut clips: Vec<Rect> = Vec::new();
    for op in ops {
        paint_single(&mut img, op, &mut clips, None);
    }
    img
}

/// Repaint only the pixels within `dirty_rects` using clear + relevant paint ops,
/// returning the number of pixels actually touched for incremental frame benchmarking.
pub fn rasterize_dirty(
    ops: &[PaintOp],
    dirty_rects: &[Rect],
    clear: Color,
    img: &mut Image,
) -> usize {
    rasterize_dirty_with_stats(ops, dirty_rects, clear, img).pixels_touched
}

/// Repaint only `dirty_rects`, culling non-intersecting `PaintOp`s in O(1) before rasterization.
pub fn rasterize_dirty_with_stats(
    ops: &[PaintOp],
    dirty_rects: &[Rect],
    clear: Color,
    img: &mut Image,
) -> RasterDirtyStats {
    let mut stats = RasterDirtyStats::default();
    for dirty in dirty_rects {
        stats.pixels_touched += img.fill_rect_clipped(*dirty, clear, Some(*dirty));
        let mut clips: Vec<Rect> = vec![*dirty];
        for op in ops {
            if let Some(bounds) = paint_op_bounds(op) {
                match effective_clip(&clips, Some(*dirty)) {
                    ClipState::Empty => {
                        stats.ops_culled += 1;
                        continue;
                    }
                    ClipState::Bounded(c) if !bounds.intersects(&c) => {
                        stats.ops_culled += 1;
                        continue;
                    }
                    _ => {}
                }
            }
            stats.ops_evaluated += 1;
            stats.pixels_touched += paint_single(img, op, &mut clips, Some(*dirty));
        }
    }
    stats
}

#[derive(Clone, Copy)]
enum ClipState {
    Unbounded,
    Bounded(Rect),
    Empty,
}

fn active_clip(clips: &[Rect]) -> ClipState {
    if clips.is_empty() {
        return ClipState::Unbounded;
    }
    let mut cur = clips[0];
    for r in &clips[1..] {
        match cur.intersect(r) {
            Some(next) => cur = next,
            None => return ClipState::Empty,
        }
    }
    ClipState::Bounded(cur)
}

fn effective_clip(clips: &[Rect], dirty: Option<Rect>) -> ClipState {
    match (active_clip(clips), dirty) {
        (ClipState::Empty, _) => ClipState::Empty,
        (ClipState::Unbounded, Some(d)) => ClipState::Bounded(d),
        (ClipState::Unbounded, None) => ClipState::Unbounded,
        (ClipState::Bounded(a), Some(d)) => match a.intersect(&d) {
            Some(c) => ClipState::Bounded(c),
            None => ClipState::Empty,
        },
        (ClipState::Bounded(a), None) => ClipState::Bounded(a),
    }
}

fn paint_single(
    img: &mut Image,
    op: &PaintOp,
    clips: &mut Vec<Rect>,
    dirty: Option<Rect>,
) -> usize {
    let clip = match effective_clip(clips, dirty) {
        ClipState::Empty => {
            match op {
                PaintOp::PushClip(r) => clips.push(*r),
                PaintOp::PopClip => {
                    clips.pop();
                }
                _ => {}
            }
            return 0;
        }
        ClipState::Bounded(r) => Some(r),
        ClipState::Unbounded => None,
    };

    match op {
        PaintOp::PushClip(r) => {
            clips.push(*r);
            0
        }
        PaintOp::PopClip => {
            clips.pop();
            0
        }
        PaintOp::FillRect { rect, color } => img.fill_rect_clipped(*rect, *color, clip),
        PaintOp::StrokeRect { rect, color, width } => {
            let w = width.max(1.0);
            img.fill_rect_clipped(Rect::new(rect.x, rect.y, rect.w, w), *color, clip)
                + img.fill_rect_clipped(
                    Rect::new(rect.x, rect.y + rect.h - w, rect.w, w),
                    *color,
                    clip,
                )
                + img.fill_rect_clipped(Rect::new(rect.x, rect.y, w, rect.h), *color, clip)
                + img.fill_rect_clipped(
                    Rect::new(rect.x + rect.w - w, rect.y, w, rect.h),
                    *color,
                    clip,
                )
        }
        PaintOp::FillRoundedRect {
            rect,
            radius,
            color,
        } => img.fill_rounded_rect(*rect, *radius, *color, clip),
        PaintOp::StrokeRoundedRect {
            rect,
            radius,
            color,
            width,
        } => img.stroke_rounded_rect(*rect, *radius, *color, *width, clip),
        PaintOp::BoxShadow {
            rect,
            radius,
            offset_x,
            offset_y,
            blur,
            color,
        } => {
            let steps = 3;
            let mut touched = 0usize;
            for step in 1..=steps {
                let exp = (*blur / steps as f32) * step as f32;
                let mut sc = *color;
                sc.a *= 1.0 / (steps as f32 + 1.0);
                let sr = Rect::new(
                    rect.x + *offset_x - exp,
                    rect.y + *offset_y - exp,
                    rect.w + 2.0 * exp,
                    rect.h + 2.0 * exp,
                );
                touched += img.fill_rounded_rect(sr, *radius + exp * 0.5, sc, clip);
            }
            touched
        }
        PaintOp::Text {
            x,
            y,
            text,
            color,
            size,
        } => img.draw_text(*x, *y, text, *color, *size, clip),
    }
}

fn to8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}
