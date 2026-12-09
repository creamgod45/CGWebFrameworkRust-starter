use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::view::minijinja::Environment;

fn render(template: &str) -> String {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);

    environment.render_str(template, ()).expect("template renders")
}

#[test]
fn template_functions_render_the_same_markup_as_the_builders() {
    assert_eq!(
        render(r#"{{ cg_badge("Draft", color="warning") }}"#),
        Badge::new("Draft").color(Color::Warning).render().into_string()
    );

    assert_eq!(
        render(r#"{{ cg_button("Save", icon="check", type="submit", attrs={"class": "w-full", "data-x": 1}) }}"#),
        Button::new("Save")
            .icon("check")
            .button_type(ButtonType::Submit)
            .class("w-full")
            .attribute("data-x", "1")
            .render()
            .into_string(),
    );
}

#[test]
fn template_labels_are_escaped_unless_marked_safe() {
    assert!(render(r#"{{ cg_badge("<b>x</b>") }}"#).contains("&lt;b&gt;x&lt;/b&gt;"));
    assert!(render(r#"{{ cg_badge("<b>x</b>"|safe) }}"#).contains("<b>x</b>"));
}

#[test]
fn invalid_options_fail_with_the_php_message() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);

    let error = environment
        .render_str(r#"{{ cg_badge("x", color="pink") }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("color 不支援 [pink]"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_button("x", icon_only=true) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("iconOnly Action 必須設定 icon"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_badge("x", colour="red") }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("colour"), "{error}");
}

#[test]
fn boolean_button_values_follow_php() {
    assert!(render(r#"{{ cg_button("x", name="flag", value=true) }}"#).contains(r#"name="flag" value="1""#));
}

#[test]
fn all_61_template_functions_render_from_minijinja() {
    let calls = [
        r#"{{ cg_badge("New") }}"#,
        r#"{{ cg_heading("Title", level=2) }}"#,
        r#"{{ cg_icon("check") }}"#,
        r#"{{ cg_image("/a.png", alt="A") }}"#,
        r#"{{ cg_label("Name", for="name") }}"#,
        r#"{{ cg_separator() }}"#,
        r#"{{ cg_stack(items=[cg_badge("A")]) }}"#,
        r#"{{ cg_button("Save") }}"#,
        r#"{{ cg_button_group(items=[cg_button("A")]) }}"#,
        r#"{{ cg_dropdown_menu("More", items=[cg_button("Edit")]) }}"#,
        r#"{{ cg_link("Docs", "/docs") }}"#,
        r#"{{ cg_checkbox("agree", label="Agree") }}"#,
        r#"{{ cg_color_picker("brand", label="Color") }}"#,
        r#"{{ cg_combobox("city", label="City", options=[{"value": "tpe", "label": "Taipei"}]) }}"#,
        r#"{{ cg_date_input("dob", label="Date") }}"#,
        r#"{{ cg_date_picker("due", label="Due") }}"#,
        r#"{{ cg_file_upload("avatar", label="Avatar") }}"#,
        r#"{{ cg_radio_button("plan", "pro", label="Pro") }}"#,
        r#"{{ cg_rating("score", label="Score", value=4) }}"#,
        r#"{{ cg_rich_text_editor("body", label="Body") }}"#,
        r#"{{ cg_search_input("q", label="Search") }}"#,
        r#"{{ cg_segmented_control("view", label="View", options=[{"value": "grid", "label": "Grid"}]) }}"#,
        r#"{{ cg_select("lang", label="Lang", options=[{"value": "zh", "label": "中文"}]) }}"#,
        r#"{{ cg_slider("vol", label="Volume", value=50) }}"#,
        r#"{{ cg_text_area("bio", label="Bio") }}"#,
        r#"{{ cg_text_input("email", label="Email") }}"#,
        r#"{{ cg_toggle("dark", label="Dark") }}"#,
        r#"{{ cg_accordion(items=[{"key": "q1", "label": "Q1", "content": "A1"}]) }}"#,
        r#"{{ cg_chart("sales", series=[{"field": "rev", "label": "Revenue"}]) }}"#,
        r#"{{ cg_item_list(items=[{"key": "i1", "label": "Item 1"}]) }}"#,
        r#"{{ cg_table(columns=[{"key": "name", "label": "Name"}], rows=[{"key": "r1", "name": "Alice"}]) }}"#,
        r#"{{ cg_tabs(tabs=[{"key": "t1", "label": "Tab 1", "content": "Body"}]) }}"#,
        r#"{{ cg_tree_view(nodes=[{"key": "n1", "label": "Root"}]) }}"#,
        r#"{{ cg_alert("Saved", type="success") }}"#,
        r#"{{ cg_callout("Tip", type="info") }}"#,
        r#"{{ cg_toast("Done", type="success") }}"#,
        r#"{{ cg_breadcrumbs(items=[{"key": "home", "label": "Home", "url": "/"}]) }}"#,
        r#"{{ cg_navigation(items=[{"key": "home", "label": "Home", "url": "/"}]) }}"#,
        r#"{{ cg_pagination(1, 3, "/items") }}"#,
        r#"{{ cg_progress_bar("Upload", value=60) }}"#,
        r#"{{ cg_progress_indicator("Sync", value=75) }}"#,
        r#"{{ cg_skeleton() }}"#,
        r#"{{ cg_spinner() }}"#,
        r#"{{ cg_stepper(steps=[{"key": "s1", "label": "Step 1"}]) }}"#,
        r#"{{ cg_avatar("Alice") }}"#,
        r#"{{ cg_card(title="Card", body="Hello") }}"#,
        r#"{{ cg_carousel(slides=[{"key": "s1", "content": "Slide 1"}]) }}"#,
        r#"{{ cg_file("report.pdf", "/files/report.pdf") }}"#,
        r#"{{ cg_quote("Keep it simple.") }}"#,
        r#"{{ cg_sound("/audio/demo.mp3") }}"#,
        r#"{{ cg_video("/video/demo.mp4") }}"#,
        r#"{{ cg_drawer("filters", title="Filters") }}"#,
        r#"{{ cg_modal("confirm", title="Confirm") }}"#,
        r#"{{ cg_popover(cg_button("Open"), "Details", title="Info") }}"#,
        r#"{{ cg_tooltip(cg_button("Info"), "Helpful hint") }}"#,
        r#"{{ cg_field_set("Account", items=[cg_text_input("user")]) }}"#,
        r#"{{ cg_footer(copyright="© 2026") }}"#,
        r#"{{ cg_header(brand="CG", brand_url="/") }}"#,
        r#"{{ cg_hero("Welcome") }}"#,
        r#"{{ cg_skip_link("main") }}"#,
        r#"{{ cg_visually_hidden("Hidden") }}"#,
    ];

    assert_eq!(calls.len(), 61);
    for tpl in calls {
        let out = render(tpl);
        assert!(out.starts_with('<'), "template `{tpl}` rendered: {out}");
    }
}

#[test]
fn schema_page_and_cluster_templates_match_the_builders() {
    use cg_component::{Cluster, Page, Schema};

    let built = Cluster::new("Admin")
        .page(Page::new("Users").schema(Schema::entries().push(Badge::new("New"))))
        .page(Page::new("Settings"))
        .active_page("users")
        .render()
        .into_string();

    let templated = render(
        r#"{{ cg_cluster(label="Admin", pages=[
            {"title": "Users", "schemas": [cg_schema(items=[cg_badge("New")])]},
            {"title": "Settings"},
        ], active="users") }}"#,
    );

    assert_eq!(templated, built);
}

#[test]
fn structure_layers_compose_with_other_components() {
    use cg_component::{Alert, Card, Cluster, Page, Schema, Select, Stack, Table, TableColumn, TableRow, TextInput};

    let form = Schema::form()
        .method("POST")
        .action("/users")
        .csrf(Some("tok"))
        .push(TextInput::new("name", Some("姓名".into())))
        .push(Select::new("role", Some("角色".into())))
        .push(Button::new("儲存").button_type(ButtonType::Submit));
    let table = Table::default()
        .columns([TableColumn::new("id", "ID")])
        .rows([TableRow::new("1").cell("id", "1")]);
    let html = Cluster::new("後台")
        .page(
            Page::new("使用者")
                .schema(Schema::entries().push(Alert::new("hi")).push(Card::new()).push(&table))
                .schema(Schema::actions().push(Stack::new().push(Badge::new("x"))))
                .schema(form),
        )
        .active_page("使用者")
        .render()
        .into_string();

    for needle in [
        "cg-alert",
        "cg-card",
        "cg-table",
        "cg-stack",
        "cg-badge",
        r#"name="name""#,
        r#"name="role""#,
        "cg-button",
    ] {
        assert!(html.contains(needle), "missing {needle} in {html}");
    }
}

#[test]
fn containers_take_several_components_by_value() {
    use cg_component::{Checkbox, Schema, TextInput};

    let one_by_one = Schema::entries()
        .push(Badge::new("a"))
        .push(Button::new("b"))
        .render()
        .into_string();
    let tuple = Schema::entries()
        .push((Badge::new("a"), Button::new("b")))
        .render()
        .into_string();
    assert_eq!(tuple, one_by_one);

    let badges = Schema::entries()
        .push([Badge::new("a"), Badge::new("b")])
        .push(vec![Badge::new("c")])
        .push(None::<Badge>)
        .render()
        .into_string();
    assert_eq!(badges.matches("cg-badge__label").count(), 3);

    assert_eq!(
        TextInput::new("name", "姓名").render().into_string(),
        TextInput::new("name", Some("姓名".into())).render().into_string(),
    );
    assert!(!Checkbox::new("agree", None).render().as_str().contains("<label"));
}

#[test]
fn render_object_matches_the_runtime_attributes() {
    use cg_component::runtime::{self, Allow};

    let expected = runtime::render_object("tickets", &[Allow::StateRead, Allow::StateWrite]).render(&[]);
    assert_eq!(
        render(r#"<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>"#),
        format!("<section{expected}>")
    );
    assert_eq!(
        render(r#"{{ cg_render_object("tickets", allow=["state:read", "state:write"]) }}"#),
        expected
    );
    assert_eq!(
        render(r#"{{ cg_render_object("clock") }}"#),
        r#" data-render-blade-object="clock""#
    );
}

#[test]
fn render_object_rejects_unknown_permissions() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);

    let error = environment
        .render_str(r#"{{ cg_render_object("x", ["state:delete"]) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("state:delete"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_render_object("x", ["render"], allow=["render"]) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("只能給一次"), "{error}");
}
