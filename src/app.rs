use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::example_middleware;
use crate::http::view_compose;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    crate::cg::register();

    Application::configure()
        .with_providers(|providers| {
            providers.add(cg_component::CgServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(example_middleware).append(view_compose::share_menu);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
