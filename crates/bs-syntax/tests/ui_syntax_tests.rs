use bs_syntax::ast::{ItemKind, StyleItem, ViewNode};
use bs_syntax::fmt::format_source;
use bs_syntax::parser::Parser;

#[test]
fn parses_full_declarative_component_view_behavior_mixin_tokens() {
    let src = r##"tokens AppTheme:
    color:
        bg = oklch(0.98 0.01 250)
        ink: oklch(0.2 0.02 250)
        accent = oklch(0.55 0.22 250)
    space:
        sm: 8px
        md = 16px

mixin CardSurface(pad_amt: px = 16px):
    bg: $color.bg
    pad: pad_amt
    radius: 12px

behavior AutoFocus():
    on mount():
        let ready = true

view Badge(label: str, tone: str = "info"):
    span.badge [role="status"]:
        "{label}"

component Counter(initial: int = 0):
    logic:
        state count: int = initial
        derived doubled: int = count * 2

        fn inc():
            count += 1

    view:
        let summary = "Total: {doubled}"
        main:
            h1 "Counter"
            use Badge(label: summary):
                slot:
                    text "Default"
            row:
                button("+", on:click = inc, aria_label: "Increase")
                button.primary [on:click = inc]:
                    "Increment"
            input [type="text", aria_label="Count", bind: count]

    style AppTheme:
        use CardSurface($space.md)
        layout: stack(vertical, gap: $space.sm)
        color: $color.ink
        bg: $color.bg
        when hover:
            bg: $color.accent
        @env(reduced_motion: true):
            motion: none
"##;

    let prog = Parser::parse_source(src).expect("should parse UI program");
    assert!(prog
        .items
        .iter()
        .any(|i| matches!(i.kind, ItemKind::TokensDecl(_))));
    assert!(prog
        .items
        .iter()
        .any(|i| matches!(i.kind, ItemKind::Mixin(_))));
    assert!(prog
        .items
        .iter()
        .any(|i| matches!(i.kind, ItemKind::Behavior(_))));
    assert!(prog
        .items
        .iter()
        .any(|i| matches!(i.kind, ItemKind::ViewDecl(_))));
    let comp = prog
        .items
        .iter()
        .find_map(|i| match &i.kind {
            ItemKind::Component(c) => Some(c),
            _ => None,
        })
        .expect("Counter component");
    assert!(!comp.logic.is_empty());
    assert!(!comp.view.is_empty());
    assert!(comp.style.iter().any(|s| matches!(
        s,
        StyleItem::Env { .. } | StyleItem::When { .. } | StyleItem::Prop { .. }
    )));
    assert!(matches!(comp.view[0], ViewNode::Let { .. }));

    let formatted = format_source(src).expect("formatter should format UI program");
    let formatted_again = format_source(&formatted).expect("formatter must be idempotent");
    assert_eq!(formatted, formatted_again);
}

#[test]
fn parses_indented_event_handlers_and_direct_component_calls() {
    let src = r#"view Card(title: str):
    box.card:
        heading "{title}"
        slot body:
            text "Empty"

component Panel():
    logic:
        state open: bool = false
        state query: str = ""

    view:
        Card(title: "Settings"):
            button "Toggle":
                on:click: open = not open
                aria_label: "Toggle settings"
            input:
                aria_label: "Filter"
                on:input(ev): query = ev
                bind: query
"#;

    let prog = Parser::parse_source(src).expect("should parse ergonomic handlers & direct Card()");
    assert_eq!(prog.items.len(), 2);
}

#[test]
fn parses_concise_component_elif_keyed_loop_and_styled_selectors() {
    let src = r#"component TodoList(items: List<str>):
    state filter: str = "all"
    state active: bool = true

    view:
        box:
            if filter == "all":
                "All"
            elif filter == "active":
                "Active"
            else:
                "Done"
            ul:
                for item in items key: item:
                    li:
                        use FocusTrap()
                        use Card():
                            "{item}"

    style:
        button.primary:
            bg: $color.accent
            when hover:
                opacity: 0.9
"#;

    let prog = Parser::parse_source(src).expect("should parse concise UI constructs");
    assert_eq!(prog.items.len(), 1);
}

#[test]
fn parses_mixin_inheritance_env_blocks_and_compound_selectors() {
    let src = r#"mixin BaseBtn(bg_color: color = $color.accent):
    bg: bg_color
    pad: [8px, 16px]

mixin DangerBtn(BaseBtn, radius_px: px = 10px):
    bg: oklch(0.6 0.25 25)
    radius: radius_px

component FormBox():
    state val: str = ""

    view:
        main aria-label="Main container":
            input aria-label="Email" bind=val

    style:
        .btn:hover:
            opacity: 0.9
        [selected]:
            bg: $color.accent
        @env(width < 720px and input: touch):
            .btn:
                pad: [12px, 20px]
"#;

    let prog = Parser::parse_source(src).expect("should parse mixin inheritance, env, selectors");
    assert_eq!(prog.items.len(), 3);
    if let ItemKind::Mixin(m) = &prog.items[1].kind {
        assert_eq!(m.base.as_deref(), Some("BaseBtn"));
        assert_eq!(m.params.len(), 1);
    } else {
        panic!("expected Mixin");
    }
    if let ItemKind::Component(c) = &prog.items[2].kind {
        assert_eq!(c.style.len(), 3);
        if let StyleItem::Env { conds, .. } = &c.style[2] {
            assert_eq!(conds[0], "width < 720px and input: touch");
        } else {
            panic!("expected @env rule");
        }
    } else {
        panic!("expected Component");
    }
}
