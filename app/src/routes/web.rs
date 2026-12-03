use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::hello;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/hello-rust", hello::check);

    route.fallback(async || laravel::abort(404));
}
