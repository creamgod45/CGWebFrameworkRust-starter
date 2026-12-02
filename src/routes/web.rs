use laravel::prelude::*;

use crate::http::handlers::{component_example, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/components", component_example::show);

    route.fallback(async || laravel::abort(404));
}
