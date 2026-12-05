use bs_ir::value::Value;
use bs_platform::{CapsuleLifecycle, CapsuleSpec, ChannelPolicy, PlatformWorkspace};
use bs_render::{paint::Color, rect_at_path, Rect};
use bs_runtime::scene::{render_scene_text, RenderPatch};

const COUNTER_APP: &str = r###"
component Counter:
    logic:
        state count: i64 = 0
        fn inc():
            count = count + 1
    style:
        bg: "oklch(0.97 0.01 240)"
        padding: 12px
        gap: 8px
    view:
        column:
            text "Count: {count}" color="#111827"
            button on:click=inc() bg="#2563eb" color="#ffffff" height=40px:
                text "Increment"
"###;

const SANDBOXED_STORAGE_APP: &str = r###"
fn read_store() -> i64 uses { Storage }:
    99

fn main() -> i64 uses { Storage }:
    read_store()
"###;

const SPIN_LOOP_APP: &str = r###"
fn main() -> i64:
    let mut i = 0
    while true:
        i = i + 1
    i
"###;

#[test]
fn content_store_deduplicates_units_across_isolated_capsules() {
    let mut ws = PlatformWorkspace::new();
    let hash = ws
        .install_source(COUNTER_APP, None)
        .expect("install source");
    for _ in 0..9 {
        let h2 = ws.install_source(COUNTER_APP, None).expect("dedup install");
        assert_eq!(h2, hash);
    }

    let mut caps = Vec::new();
    for i in 0..10 {
        let id = ws
            .spawn(CapsuleSpec::new(format!("tab-{i}"), &hash).with_viewport(480.0, 320.0))
            .expect("spawn capsule");
        caps.push(id);
    }

    let stats = ws.memory_stats();
    assert_eq!(stats.active_capsules, 10);
    assert_eq!(stats.unique_units, 1);
    assert_eq!(stats.shared_unit_dedup_hits, 9);
    assert!(stats.avoided_duplicate_bytes > 0);

    // Clicking capsule 0 twice mutates only capsule 0; capsule 1 stays independent at 0.
    let btn_path = ws
        .capsule(caps[0])
        .unwrap()
        .live
        .as_ref()
        .unwrap()
        .first_event_path("click")
        .expect("click path");
    let btn_rect = rect_at_path(&ws.capsule(caps[0]).unwrap().layout, &btn_path).unwrap();
    let cx = btn_rect.x + btn_rect.w * 0.5;
    let cy = btn_rect.y + btn_rect.h * 0.5;

    let res1 = ws.dispatch_pointer_click(caps[0], cx, cy).unwrap();
    assert!(res1.handled);
    assert!(res1
        .patches
        .iter()
        .any(|p| matches!(p, RenderPatch::SetText { text, .. } if text == "Count: 1")));
    assert!(
        res1.dirty_pixels_touched > 0 && res1.dirty_pixels_touched < res1.full_frame_pixels / 2,
        "dirty repaint touched {} vs full {}",
        res1.dirty_pixels_touched,
        res1.full_frame_pixels
    );

    let res2 = ws.dispatch_pointer_click(caps[0], cx, cy).unwrap();
    assert!(res2.handled);

    let txt0 = render_scene_text(&ws.capsule(caps[0]).unwrap().live.as_ref().unwrap().scene);
    let txt1 = render_scene_text(&ws.capsule(caps[1]).unwrap().live.as_ref().unwrap().scene);
    assert!(txt0.contains("Count: 2"), "got {txt0}");
    assert!(txt1.contains("Count: 0"), "got {txt1}");
}

#[test]
fn hibernate_releases_buffers_and_wake_restores_exact_reactive_state() {
    let mut ws = PlatformWorkspace::new();
    let hash = ws.install_source(COUNTER_APP, None).unwrap();
    let id = ws
        .spawn(CapsuleSpec::new("notes", &hash).with_viewport(640.0, 480.0))
        .unwrap();

    let btn_path = ws
        .capsule(id)
        .unwrap()
        .live
        .as_ref()
        .unwrap()
        .first_event_path("click")
        .unwrap();
    let btn_rect = rect_at_path(&ws.capsule(id).unwrap().layout, &btn_path).unwrap();
    let (cx, cy) = (btn_rect.x + btn_rect.w * 0.5, btn_rect.y + btn_rect.h * 0.5);

    for _ in 0..3 {
        let r = ws.dispatch_pointer_click(id, cx, cy).unwrap();
        assert!(r.handled);
    }

    let active_bytes = ws.capsule(id).unwrap().memory_footprint().total_bytes();
    ws.hibernate_capsule(id).unwrap();

    let hib_cap = ws.capsule(id).unwrap();
    assert_eq!(hib_cap.lifecycle, CapsuleLifecycle::Hibernated);
    assert!(hib_cap.framebuffer.is_none());
    let hib_bytes = hib_cap.memory_footprint().total_bytes();
    assert!(
        hib_bytes < active_bytes / 10,
        "expected >=10x footprint drop on hibernate: active={active_bytes}, hib={hib_bytes}"
    );

    ws.wake_capsule(id).unwrap();
    let woken = ws.capsule(id).unwrap();
    assert_eq!(woken.lifecycle, CapsuleLifecycle::Active);
    assert!(woken.framebuffer.is_some());
    let txt = render_scene_text(&woken.live.as_ref().unwrap().scene);
    assert!(txt.contains("Count: 3"), "state after wake: {txt}");

    // Interactivity survives hibernate -> wake cycle seamlessly.
    let after = ws.dispatch_pointer_click(id, cx, cy).unwrap();
    assert!(after
        .patches
        .iter()
        .any(|p| matches!(p, RenderPatch::SetText { text, .. } if text == "Count: 4")));
}

#[test]
fn monotonic_capability_attenuation_transitive_revocation_and_bounded_compositing() {
    let mut ws = PlatformWorkspace::new();
    let parent_src = r###"
component Shell:
    style:
        bg: "#f8fafc"
    view:
        column:
            text "Workspace Shell"
"###;
    let child_ui_src = r###"
component Widget:
    style:
        bg: "#ef4444"
    view:
        text "Plugin" color="#ffffff"
"###;
    let h_parent = ws.install_source(parent_src, None).unwrap();
    let h_child_ui = ws.install_source(child_ui_src, None).unwrap();
    let h_storage = ws.install_source(SANDBOXED_STORAGE_APP, None).unwrap();

    let parent_id = ws
        .spawn(
            CapsuleSpec::new("shell", &h_parent)
                .with_caps(["Storage", "Clock"])
                .with_viewport(200.0, 200.0),
        )
        .unwrap();

    // Privilege escalation (`Net` not held by parent) must fail cleanly with E-402.
    let escalation_err = ws
        .spawn_embedded(
            parent_id,
            CapsuleSpec::new("bad-child", &h_storage).with_caps(["Storage", "Net"]),
            None,
            Rect::new(0.0, 0.0, 50.0, 50.0),
        )
        .unwrap_err();
    assert_eq!(escalation_err.code, "E-402");

    // Attenuated child with `Storage` runs cleanly.
    let worker_child = ws
        .spawn_embedded(
            parent_id,
            CapsuleSpec::new("storage-worker", &h_storage).with_caps(["Storage"]),
            None,
            Rect::new(0.0, 0.0, 10.0, 10.0),
        )
        .unwrap();
    assert_eq!(
        ws.capsule(worker_child).unwrap().headless_value,
        Some(Value::Int(99))
    );

    // Transitive revocation on parent strips `Storage` from embedded child too, blocking reboot/use.
    ws.revoke_capability(parent_id, "Storage");
    assert!(!ws
        .capsule(worker_child)
        .unwrap()
        .spec
        .granted_caps
        .contains("Storage"));
    ws.hibernate_capsule(worker_child).unwrap();
    let err = ws.wake_capsule(worker_child).unwrap_err();
    assert_eq!(err.code, "E-401");

    // Bounded embedded surface composition renders child only within (20..120, 30..110).
    let ui_child = ws
        .spawn_embedded(
            parent_id,
            CapsuleSpec::new("red-widget", &h_child_ui)
                .with_caps(["Clock"])
                .with_viewport(100.0, 80.0),
            None,
            Rect::new(20.0, 30.0, 100.0, 80.0),
        )
        .unwrap();
    assert!(ws.capsule(ui_child).is_some());
    let composited = ws.composite_surface(parent_id, Color::WHITE).unwrap();
    // Pixel (22, 32) is inside child widget surface -> red component dominates.
    let inside = ((32 * composited.width + 22) * 4) as usize;
    assert!(
        composited.pixels[inside] > 200 && composited.pixels[inside + 2] < 100,
        "expected red child pixel inside embed rect, got {:?}",
        &composited.pixels[inside..inside + 4]
    );
    // Pixel (5, 5) stays outside child bounds -> parent light background.
    let outside = ((5 * composited.width + 5) * 4) as usize;
    assert!(composited.pixels[outside + 2] > 200);
}

#[test]
fn typed_ipc_blocks_secrets_and_type_mismatches_and_fuel_limits_isolate_faults() {
    let mut ws = PlatformWorkspace::new();
    let h_counter = ws.install_source(COUNTER_APP, None).unwrap();
    let h_spin = ws.install_source(SPIN_LOOP_APP, None).unwrap();

    let cap_a = ws.spawn(CapsuleSpec::new("sender", &h_counter)).unwrap();
    let cap_b = ws.spawn(CapsuleSpec::new("receiver", &h_counter)).unwrap();
    let cap_c = ws.spawn(CapsuleSpec::new("intruder", &h_counter)).unwrap();

    ws.register_service(
        cap_b,
        "metrics.ingest",
        ChannelPolicy {
            expected_type: Some("i64".to_string()),
            allow_secret: false,
            max_queue: 4,
        },
    )
    .unwrap();

    // Secret<Int> must never cross non-declassified IPC boundaries.
    let sec_err = ws
        .send_message(
            cap_a,
            "metrics.ingest",
            Value::Secret(Box::new(Value::Int(7))),
        )
        .unwrap_err();
    assert_eq!(sec_err.code, "F-501");

    // Wrong payload type rejected deterministically without JSON parsing overhead.
    let ty_err = ws
        .send_message(cap_a, "metrics.ingest", Value::Str("bad".to_string()))
        .unwrap_err();
    assert_eq!(ty_err.code, "IPC-TYPE-001");

    // Valid Int value transfers in memory cleanly.
    ws.send_message(cap_a, "metrics.ingest", Value::Int(42))
        .unwrap();

    // Only owning capsule B may receive from its channel.
    let steal_err = ws.recv_message(cap_c, "metrics.ingest").unwrap_err();
    assert_eq!(steal_err.code, "E-401");

    let msg = ws.recv_message(cap_b, "metrics.ingest").unwrap().unwrap();
    assert_eq!(msg.from_capsule, cap_a);
    assert_eq!(msg.payload, Value::Int(42));

    // Infinite-loop fault is contained by capsule fuel budget while siblings keep running.
    let fault_err = ws
        .spawn(CapsuleSpec::new("runaway", &h_spin).with_budgets(Some(50), None))
        .unwrap_err();
    assert_eq!(fault_err.code, "BSC-FUEL-001");
    assert_eq!(
        ws.capsule(cap_a).unwrap().lifecycle,
        CapsuleLifecycle::Active
    );
}

#[test]
fn surgical_reactive_incremental_layout_and_spatial_culling_metrics() {
    let app = r#"
component MultiMetricPanel:
    logic:
        state hits: i64 = 0
        state misses: i64 = 10
        state warnings: i64 = 2
        state latency: i64 = 4
        fn record_hit():
            hits = hits + 1
    view:
        column:
            text "Hits: {hits}"
            text "Misses: {misses}"
            text "Warnings: {warnings}"
            text "Latency: {latency}ms"
            button on:click=record_hit() height=40px:
                text "Hit"
"#;
    let mut ws = PlatformWorkspace::new();
    let hash = ws.install_source(app, None).unwrap();
    let cap_id = ws
        .spawn(CapsuleSpec::new("metrics", &hash).with_viewport(640.0, 480.0))
        .unwrap();

    let btn_path = ws
        .capsule(cap_id)
        .unwrap()
        .live
        .as_ref()
        .unwrap()
        .first_event_path("click")
        .unwrap();
    let btn_rect = rect_at_path(&ws.capsule(cap_id).unwrap().layout, &btn_path).unwrap();
    let res = ws
        .dispatch_pointer_click(
            cap_id,
            btn_rect.x + btn_rect.w * 0.5,
            btn_rect.y + btn_rect.h * 0.5,
        )
        .unwrap();
    assert!(res.handled);
    assert!(res
        .patches
        .iter()
        .any(|p| matches!(p, RenderPatch::SetText { text, .. } if text == "Hits: 1")));

    let m = ws.capsule(cap_id).unwrap().last_metrics;
    assert!(
        m.used_surgical_reactive,
        "expected surgical reactive path: {m:?}"
    );
    assert_eq!(
        m.surgical_slots, 1,
        "only the Hits slot depends on hits: {m:?}"
    );
    assert!(m.total_slots >= 4, "expected >= 4 tracked slots: {m:?}");
    assert!(m.layout_skipped, "expected incremental layout skip: {m:?}");
    assert!(
        m.ops_culled > 0,
        "expected out-of-bounds PaintOps culled: {m:?}"
    );
    assert!(m.dirty_pixels > 0 && m.dirty_pixels < m.full_pixels / 2);
}
