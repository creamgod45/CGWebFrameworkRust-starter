use laravel::prelude::*;

use crate::http::handlers::{component_example, runtime_demo, welcome};
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/components", component_example::show);
    route.post("/components", component_example::store);
    route.get("/runtime", runtime_demo::show);
    route.post("/runtime/login", runtime_demo::login);

    // cg-component render and Linker endpoints, under the APP_KEY-derived prefix.
    cg_component::runtime::routes::<User>(route);

    route.fallback(async || laravel::abort(404));
}
