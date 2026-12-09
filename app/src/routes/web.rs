use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::http::handlers::hello;
use crate::http::handlers::lesson;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/hello-rust", hello::check);
    route.get("/lessons/lesson-{id}", lesson::check);

    route.fallback(async || laravel::abort(404));
}
