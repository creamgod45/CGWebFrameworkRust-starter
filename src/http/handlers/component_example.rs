use cg_component::{Badge, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

/// Both ways to use components: build them in Rust and pass the markup with `with_html`, or call
/// the template functions (`cg_badge`, `cg_button`, `cg_icon`) inside the view.
pub async fn show() -> View {
    let status = Badge::new("Rust builder").color(Color::Success).icon("check").render();

    view("component-example", ()).with_html("status", status)
}
