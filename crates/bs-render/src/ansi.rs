//! ANSI terminal renderer — a dependency-free, post-browser display surface.
//!
//! Renders a display list as colored half-block pixels (`▀`) in a terminal.
//! This is a real host surface: no browser, no DOM, no CSS, no JS engine.
//! It trades fidelity for universality and zero dependencies.

use crate::layout::Rect;
use crate::paint::{Color, PaintOp};
use crate::raster::Image;

/// Render a display list to an ANSI string using half-blocks (2 vertical pixels per cell).
pub fn render_ansi(ops: &[PaintOp], width: u32, height: u32, clear: Color) -> String {
    let img = crate::raster::rasterize(ops, width, height, clear);
    image_to_ansi(&img)
}

/// Convert a raster image to ANSI half-block output.
pub fn image_to_ansi(img: &Image) -> String {
    let mut out = String::new();
    // reset
    out.push_str("\x1b[0m");
    let w = img.width as usize;
    let h = img.height as usize;
    let mut y = 0usize;
    while y < h {
        let mut x = 0usize;
        while x < w {
            let top = px(img, x, y);
            let bot = if y + 1 < h {
                px(img, x, y + 1)
            } else {
                [0, 0, 0, 255]
            };
            // top = foreground, bottom = background using ▀
            out.push_str(&format!(
                "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m▀",
                top[0], top[1], top[2], bot[0], bot[1], bot[2]
            ));
            x += 1;
        }
        out.push_str("\x1b[0m\n");
        y += 2;
    }
    out.push_str("\x1b[0m");
    out
}

fn px(img: &Image, x: usize, y: usize) -> [u8; 4] {
    let i = (y * img.width as usize + x) * 4;
    if i + 4 <= img.pixels.len() {
        [
            img.pixels[i],
            img.pixels[i + 1],
            img.pixels[i + 2],
            img.pixels[i + 3],
        ]
    } else {
        [0, 0, 0, 255]
    }
}

/// Render a simple text-only fallback (for non-color terminals / logs).
pub fn render_text_frame(ops: &[PaintOp], width: u32, height: u32) -> String {
    // Collect text ops into a coarse grid.
    let cols = (width / 8).max(20) as usize;
    let rows = (height / 16).max(6) as usize;
    let mut grid = vec![vec![' '; cols]; rows];
    let mut border = vec![vec![false; cols]; rows];
    for op in ops {
        match op {
            PaintOp::Text { x, y, text, .. } => {
                let r = ((*y / 16.0) as isize).clamp(0, rows as isize - 1) as usize;
                let start_c = ((*x / 8.0) as isize).clamp(0, cols as isize - 1) as usize;
                for (c, ch) in (start_c..cols).zip(text.chars()) {
                    grid[r][c] = ch;
                }
            }
            PaintOp::StrokeRect { rect, .. } | PaintOp::StrokeRoundedRect { rect, .. } => {
                draw_rect_outline(&mut border, rect, width, height, cols, rows);
            }
            PaintOp::FillRect { .. }
            | PaintOp::FillRoundedRect { .. }
            | PaintOp::BoxShadow { .. }
            | PaintOp::PushClip(_)
            | PaintOp::PopClip => {}
        }
    }
    let mut out = String::new();
    out.push('+');
    for _ in 0..cols {
        out.push('-');
    }
    out.push_str("+\n");
    for r in 0..rows {
        out.push('|');
        for c in 0..cols {
            if border[r][c] && grid[r][c] == ' ' {
                out.push('.');
            } else {
                out.push(grid[r][c]);
            }
        }
        out.push_str("|\n");
    }
    out.push('+');
    for _ in 0..cols {
        out.push('-');
    }
    out.push_str("+\n");
    out
}

fn draw_rect_outline(
    border: &mut [Vec<bool>],
    rect: &Rect,
    vw: u32,
    vh: u32,
    cols: usize,
    rows: usize,
) {
    let x0 = ((rect.x / vw as f32) * cols as f32).floor().max(0.0) as usize;
    let y0 = ((rect.y / vh as f32) * rows as f32).floor().max(0.0) as usize;
    let x1 = (((rect.x + rect.w) / vw as f32) * cols as f32)
        .ceil()
        .min(cols as f32 - 1.0)
        .max(0.0) as usize;
    let y1 = (((rect.y + rect.h) / vh as f32) * rows as f32)
        .ceil()
        .min(rows as f32 - 1.0)
        .max(0.0) as usize;
    for x in x0..=x1.min(cols - 1) {
        if y0 < rows {
            border[y0][x] = true;
        }
        if y1 < rows {
            border[y1][x] = true;
        }
    }
    for row in border.iter_mut().take(y1.min(rows - 1) + 1).skip(y0) {
        if x0 < cols {
            row[x0] = true;
        }
        if x1 < cols {
            row[x1] = true;
        }
    }
}
