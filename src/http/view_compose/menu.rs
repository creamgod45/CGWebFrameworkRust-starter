use laravel::http::{Next, middleware};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::User;

#[derive(Clone, Debug, Serialize)]
pub struct MenuItem {
    pub url: String,
    pub name: String,
    pub is_active: bool,
    pub children: Vec<Self>,
}

/// Shares `menu` with every view rendered under the `web` middleware group (web session guard).
#[middleware]
pub async fn share_menu(request: Request, next: Next) -> laravel::Result<Response> {
    let logged_in = request.user::<User>().await?.is_some();
    let items = build(request.uri().path(), logged_in);

    laravel::view::share("menu", items);

    Ok(next.run(request).await)
}

#[must_use]
pub fn build(path: &str, _logged_in: bool) -> Vec<MenuItem> {
    let current = normalize(path);

    vec![
        item("/", "首頁", current == "/"),
        item("/components", "元件", current == "/components"),
        item("/runtime", "Runtime", current == "/runtime"),
    ]
}

fn item(url: &str, name: &str, is_active: bool) -> MenuItem {
    MenuItem {
        url: url.to_owned(),
        name: name.to_owned(),
        is_active,
        children: Vec::new(),
    }
}

fn normalize(path: &str) -> &str {
    let trimmed = path.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/');
    if trimmed.is_empty() { "/" } else { trimmed }
}
