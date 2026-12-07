use crate::models::User;
use cg_component::{Badge, Color, Component, Pagination, Table, TableColumn, TableRow};
use laravel::prelude::*;
use laravel::view::View;

/// Both ways to use components: build them in Rust and pass the markup with `with_html`, or call
/// the template functions (`cg_badge`, `cg_button`, `cg_icon`) inside the view.
pub async fn show() -> laravel::Result<View> {
    let status = Badge::new("Rust builder").color(Color::Success).icon("check").render();
    let page = User::query().order_by(User::id.desc()).paginate(5).await?;

    let rows = page.items().iter().map(|user| {
        TableRow::new(user.id.to_string())
            .cell("name", &*user.name)
            .cell("email", &*user.email)
    });
    let table = Table::default()
        .columns([
            TableColumn::new("id", "ID"),
            TableColumn::new("name", "姓名"),
            TableColumn::new("email", "Email"),
            TableColumn::new("create_at", "建立時間"),
            TableColumn::new("update_at", "更新時間"),
        ])
        .rows(rows)
        .pagination(Pagination::new(
            page.current_page() as u64,
            page.last_page() as u64,
            "/components",
        ));

    Ok(view("component-example", ())
        .with_html("status", status)
        .with_html("table", table.render()))
}
