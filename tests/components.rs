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
