use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_component_example_renders_rust_and_template_components(app: Application) {
    app.get("/components")
        .await
        .assert_ok()
        .assert_view_is("component-example")
        .assert_see_html(
            Badge::new("Rust builder")
                .color(Color::Success)
                .icon("check")
                .render()
                .as_str(),
        )
        .assert_see_html(Badge::new("Template function").color(Color::Primary).render().as_str())
        .assert_see_html(
            Button::new("送出")
                .icon("check")
                .button_type(ButtonType::Submit)
                .render()
                .as_str(),
        );
}

#[laravel::test]
async fn form_fields_show_validation_errors_and_old_input(app: Application) {
    let page = app
        .post("/components")
        .from("/components")
        .form([("name", ""), ("email", "not-an-email")])
        .follow_redirects()
        .await;

    page.assert_ok()
        .assert_see_html(r#"<div class="cg-field has-error" data-field="name">"#)
        .assert_see_html(r#"<p id="cg-field-name-error" class="cg-field__error" role="alert">"#)
        .assert_see_html(r#"<p id="template-name-error" class="cg-field__error" role="alert">"#)
        .assert_see_html(r#"<p id="cg-field-email-error" class="cg-field__error" role="alert">"#)
        .assert_see_html(r#"<p id="template-email-error" class="cg-field__error" role="alert">"#)
        .assert_see_html(r#"value="not-an-email""#);
}

#[laravel::test]
async fn form_fields_render_clean_without_a_failed_submission(app: Application) {
    app.get("/components")
        .await
        .assert_ok()
        .assert_dont_see_html("cg-field__error")
        .assert_dont_see_html("has-error");
}

#[laravel::test]
async fn a_valid_contact_redirects_back_with_status(app: Application) {
    app.post("/components")
        .from("/components")
        .form([("name", "Taylor"), ("email", "taylor@laravel.com")])
        .await
        .assert_redirect_back_without_errors();
}
