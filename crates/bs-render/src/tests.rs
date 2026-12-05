use crate::*;
use bs_syntax::parser::Parser;

fn prog(src: &str) -> bs_syntax::ast::Program {
    Parser::parse_source(src).expect("parse")
}

#[test]
fn scene_from_component_lowers_native_not_html() {
    let p = prog(
        "component Card:\n    view:\n        column:\n            text \"Hello\"\n            button \"Save\"\n",
    );
    let scene = scene_from_program(&p);
    assert_eq!(scene.len(), 1);
    let comp = &scene[0];
    assert_eq!(comp.tag, "component");
    assert!(comp.classes.contains(&"Card".to_string()));
    // No HTML tags leak into the native scene.
    let dbg = format!("{scene:?}");
    assert!(!dbg.contains("div"));
    assert!(!dbg.contains("<html"));
    // Text child present somewhere in the subtree.
    fn has_text(n: &SceneNode) -> bool {
        n.kind == NodeKind::Text || n.children.iter().any(has_text)
    }
    assert!(has_text(comp));
}

#[test]
fn layout_column_stacks_and_fills_width() {
    let scene = vec![SceneNode::container("column"), SceneNode::text("x")];
    let vp = Viewport {
        width: 100.0,
        height: 100.0,
    };
    let laid = layout::layout_scene(&scene, vp);
    assert_eq!(laid[0].rect.w, 100.0);
    // second node starts below first
    assert!(laid[1].rect.y >= laid[0].rect.y + laid[0].rect.h - 1e-3);
}

#[test]
fn layout_row_splits_width() {
    let mut row = SceneNode::container("row");
    row.children = vec![SceneNode::container("box"), SceneNode::container("box")];
    let vp = Viewport {
        width: 200.0,
        height: 100.0,
    };
    let laid = layout::layout_scene(&[row], vp);
    let kids = &laid[0].children;
    assert_eq!(kids.len(), 2);
    assert!((kids[0].rect.w - kids[1].rect.w).abs() < 1e-3);
    assert!(kids[1].rect.x >= kids[0].rect.x + kids[0].rect.w - 1e-3);
}

#[test]
fn display_list_has_fill_and_text() {
    let mut n = SceneNode::container("box");
    n.style
        .push(("background".to_string(), "#ff0000".to_string()));
    n.text = Some("hi".to_string());
    n.kind = NodeKind::Container;
    let laid = layout::layout_scene(&[n], Viewport::default());
    let ops = paint::display_list(&laid);
    assert!(ops.iter().any(|o| matches!(o, PaintOp::FillRect { .. })));
    assert!(ops.iter().any(|o| matches!(o, PaintOp::Text { .. })));
}

#[test]
fn software_raster_fills_rect_and_writes_ppm() {
    let ops = vec![PaintOp::FillRect {
        rect: Rect::new(0.0, 0.0, 4.0, 4.0),
        color: Color::rgba(1.0, 0.0, 0.0, 1.0),
    }];
    let img = raster::rasterize(&ops, 4, 4, Color::WHITE);
    assert_eq!(img.width, 4);
    // first pixel red
    assert_eq!(&img.pixels[0..4], &[255, 0, 0, 255]);
    let ppm = img.to_ppm(Color::WHITE);
    assert!(ppm.starts_with(b"P6\n4 4\n255\n"));
    assert_eq!(ppm.len(), b"P6\n4 4\n255\n".len() + 4 * 4 * 3);
}

#[test]
fn json_display_list_is_valid_shape() {
    let ops = vec![PaintOp::Text {
        x: 1.0,
        y: 2.0,
        text: "a\"b".to_string(),
        color: Color::BLACK,
        size: 16.0,
    }];
    let j = json::display_list_json(&ops);
    assert!(j.contains("\"op\":\"text\""));
    assert!(j.contains("a\\\"b"));
}

#[test]
fn color_parses_hex() {
    assert_eq!(
        Color::parse("#ff0000"),
        Some(Color::rgba(1.0, 0.0, 0.0, 1.0))
    );
    assert_eq!(Color::parse("#f00"), Some(Color::rgba(1.0, 0.0, 0.0, 1.0)));
}

#[test]
fn render_program_pipeline_runs() {
    let p = prog("component App:\n    view:\n        text \"Hi\"\n");
    let r = render_program(
        &p,
        Viewport {
            width: 64.0,
            height: 64.0,
        },
    );
    assert!(!r.ops.is_empty());
    let img = r.rasterize(Color::WHITE);
    assert_eq!(img.width, 64);
    assert!(!r.display_list_json().is_empty());
    assert!(!r.layout_json().is_empty());
}

#[test]
fn color_parses_rgb_and_oklch() {
    let c = Color::parse("rgb(255,0,0)").unwrap();
    assert!((c.r - 1.0).abs() < 0.01 && c.g < 0.01 && c.b < 0.01);
    let o = Color::parse("oklch(50% 0.2 260)").unwrap();
    // Should produce some non-transparent blue-ish color, not crash.
    assert!(o.a > 0.99);
    assert!(o.b > o.r);

    let lab = Color::parse("oklab(0.62 0.1 -0.08)").unwrap();
    assert!(lab.a > 0.99);
    let srgb = Color::parse("srgb(0.5 0.25 0.75)").unwrap();
    assert!((srgb.r - 0.5).abs() < 0.01 && (srgb.b - 0.75).abs() < 0.01);
    let p3 = Color::parse("color(display-p3 1 0 0 / 0.5)").unwrap();
    assert!((p3.a - 0.5).abs() < 0.01 && p3.r > 0.9);
    let hsl = Color::parse("hsl(120, 100%, 50%)").unwrap();
    assert!(hsl.g > 0.99 && hsl.r < 0.01);
    assert!((Color::BLACK.contrast_ratio(&Color::WHITE) - 21.0).abs() < 0.1);
}

#[test]
fn ansi_and_text_frames_render() {
    let p = prog("component App:\n    view:\n        text \"Hello\"\n");
    let r = render_program(
        &p,
        Viewport {
            width: 80.0,
            height: 40.0,
        },
    );
    let ansi = r.ansi_frame();
    assert!(ansi.contains("\x1b["));
    let txt = r.text_frame();
    assert!(txt.contains("Hello"));
}

#[test]
fn raster_renders_glyphs_into_framebuffer() {
    let p = prog(
        "component App:\n    view:\n        column:\n            text \"Hi\" color=\"#000000\"\n",
    );
    let r = render_program(
        &p,
        Viewport {
            width: 120.0,
            height: 60.0,
        },
    );
    let img = r.rasterize(Color::WHITE);
    let non_white = img
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|px| px[0] < 240 || px[1] < 240 || px[2] < 240)
        .count();
    assert!(
        non_white > 10,
        "expected rendered glyph pixels, got {non_white}"
    );
}

#[test]
fn layout_grid_stack_hit_test_and_dirty_repaint() {
    let mut grid = SceneNode::container("grid");
    grid.style.push(("columns".into(), "2".into()));
    grid.style.push(("padding".into(), "0".into()));
    grid.style.push(("gap".into(), "10".into()));
    for i in 0..4 {
        let mut cell = SceneNode::container("box");
        cell.id = Some(format!("c{i}"));
        cell.style.push(("height".into(), "40".into()));
        cell.style.push(("bg".into(), "#3366ff".into()));
        cell.style.push(("radius".into(), "6".into()));
        grid.children.push(cell);
    }
    let vp = Viewport {
        width: 210.0,
        height: 200.0,
    };
    let laid = layout::layout_scene(&[grid], vp);
    assert_eq!(laid[0].children.len(), 4);
    assert!((laid[0].children[0].rect.w - 100.0).abs() < 0.5);
    assert!((laid[0].children[1].rect.x - 110.0).abs() < 0.5);
    assert!((laid[0].children[2].rect.y - 105.0).abs() < 0.5);

    let hit = hit_test(&laid, 120.0, 115.0);
    assert_eq!(hit, Some(vec![0, 3]));
    let r3 = rect_at_path(&laid, &[0, 3]).unwrap();
    assert!((r3.x - 110.0).abs() < 0.5 && (r3.y - 105.0).abs() < 0.5);

    let mut ops = paint::display_list(&laid);
    let mut img = raster::rasterize(&ops, 210, 200, Color::WHITE);
    // Change c3 to bright red and repaint only r3.
    ops.push(PaintOp::FillRoundedRect {
        rect: r3,
        color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        radius: 6.0,
    });
    let touched = rasterize_dirty(&ops, &[r3], Color::WHITE, &mut img);
    let full = 210usize * 200usize;
    assert!(
        touched > 0 && touched < full / 2,
        "dirty repaint touched {touched} vs full {full}"
    );
}

#[test]
fn component_style_rules_apply_to_descendants() {
    let p = prog(
        "component Panel:\n    style:\n        bg: oklch(0.95 0.01 250)\n        .card:\n            bg: \"#112233\"\n            radius: 8px\n    view:\n        box.card:\n            text \"Inside\"\n",
    );
    let scene = scene_from_program(&p);
    let comp = &scene[0];
    assert_eq!(comp.style_get("background"), Some("oklch(0.95 0.01 250)"));
    assert_eq!(comp.children[0].style_get("background"), Some("#112233"));
    let r = render_scene(
        &scene,
        Viewport {
            width: 200.0,
            height: 100.0,
        },
    );
    assert!(r
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::FillRoundedRect { radius, .. } if *radius >= 7.9)));
}

#[test]
fn clip_push_pop_isolates_pixels() {
    let ops = vec![
        PaintOp::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)),
        PaintOp::FillRect {
            rect: Rect::new(0.0, 0.0, 20.0, 20.0),
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        },
        PaintOp::PopClip,
    ];
    let img = raster::rasterize(&ops, 20, 20, Color::WHITE);
    // Pixel (5,5) is red; pixel (15,15) stays white because of clip.
    let inside = (5 * 20 + 5) * 4;
    let outside = (15 * 20 + 15) * 4;
    assert_eq!(&img.pixels[inside..inside + 3], &[255, 0, 0]);
    assert_eq!(&img.pixels[outside..outside + 3], &[255, 255, 255]);
}

#[test]
fn nested_disjoint_clip_isolates_paint_and_culls_dirty_ops() {
    let ops = vec![
        PaintOp::FillRect {
            rect: Rect::new(0.0, 0.0, 15.0, 15.0),
            color: Color::rgba(0.0, 0.0, 1.0, 1.0),
        },
        PaintOp::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)),
        PaintOp::PushClip(Rect::new(12.0, 12.0, 8.0, 8.0)), // disjoint -> ClipState::Empty
        PaintOp::FillRect {
            rect: Rect::new(0.0, 0.0, 20.0, 20.0),
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        },
        PaintOp::PopClip,
        PaintOp::FillRect {
            rect: Rect::new(2.0, 2.0, 4.0, 4.0),
            color: Color::rgba(0.0, 1.0, 0.0, 1.0),
        },
        PaintOp::PopClip,
        PaintOp::FillRect {
            rect: Rect::new(30.0, 30.0, 10.0, 10.0),
            color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        },
    ];
    let full = raster::rasterize(&ops, 40, 40, Color::WHITE);
    let p_blue = (8 * 40 + 8) * 4;
    let p_green = (3 * 40 + 3) * 4;
    let p_red_outer = (32 * 40 + 32) * 4;
    assert_eq!(&full.pixels[p_blue..p_blue + 3], &[0, 0, 255]);
    assert_eq!(&full.pixels[p_green..p_green + 3], &[0, 255, 0]);
    assert_eq!(&full.pixels[p_red_outer..p_red_outer + 3], &[255, 0, 0]);

    // Dirty repaint only in (30,30,10,10) should cull all 3 interior FillRect ops.
    let mut dirty_img = raster::Image::new(40, 40, Color::WHITE);
    let stats = rasterize_dirty_with_stats(
        &ops,
        &[Rect::new(30.0, 30.0, 10.0, 10.0)],
        Color::WHITE,
        &mut dirty_img,
    );
    assert!(stats.ops_culled >= 3, "expected culled ops, got {stats:?}");
    assert!(stats.ops_evaluated < ops.len(), "stats={stats:?}");
    assert_eq!(
        &dirty_img.pixels[p_red_outer..p_red_outer + 3],
        &[255, 0, 0]
    );
    assert_eq!(&dirty_img.pixels[p_green..p_green + 3], &[255, 255, 255]);
}

#[test]
fn incremental_layout_patches_skip_layout_only_when_geometry_preserved() {
    let p = prog(
        "component Panel:\n    view:\n        column:\n            text \"Hi\"\n            row:\n                text \"A\"\n                text \"B\"\n",
    );
    let scene = scene_from_program(&p);
    let mut layout = layout::layout_scene(
        &scene,
        Viewport {
            width: 320.0,
            height: 200.0,
        },
    );
    let orig_rects = (
        layout[0].children[0].children[0].rect,
        layout[0].children[0].children[1].rect,
    );

    // Column text with short equal/smaller replacement fits and skips layout.
    let applied = try_apply_layout_patches(
        &mut layout,
        &[
            IncrementalLayoutPatch::SetText {
                path: vec![0, 0, 0],
                text: "Ok".to_string(),
            },
            IncrementalLayoutPatch::SetStyle {
                path: vec![0, 0, 0],
                style: vec![("color".to_string(), "#224466".to_string())],
            },
        ],
    );
    assert!(applied);
    assert_eq!(
        layout[0].children[0].children[0].text.as_deref(),
        Some("Ok")
    );
    assert_eq!(layout[0].children[0].children[0].rect, orig_rects.0);
    assert_eq!(layout[0].children[0].children[1].rect, orig_rects.1);

    // Geometry-changing style key (`padding`) must fall back and avoid partial mutation.
    let before_fallback = layout[0].children[0].children[0].style.clone();
    let fallback_style = try_apply_layout_patches(
        &mut layout,
        &[
            IncrementalLayoutPatch::SetText {
                path: vec![0, 0, 0],
                text: "No".to_string(),
            },
            IncrementalLayoutPatch::SetStyle {
                path: vec![0, 0, 0],
                style: vec![("padding".to_string(), "24px".to_string())],
            },
        ],
    );
    assert!(!fallback_style);
    assert_eq!(
        layout[0].children[0].children[0].text.as_deref(),
        Some("Ok")
    );
    assert_eq!(layout[0].children[0].children[0].style, before_fallback);

    // Unfixed child inside a `row` rejects incremental text update so flex widths reflow.
    let row_fallback = try_apply_layout_patches(
        &mut layout,
        &[IncrementalLayoutPatch::SetText {
            path: vec![0, 0, 1, 0],
            text: "Much longer sibling text".to_string(),
        }],
    );
    assert!(!row_fallback);
}
