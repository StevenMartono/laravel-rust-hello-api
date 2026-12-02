use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/", async || Json(json!({ "message": "hello from laravel rust" })));

    route.fallback(async || laravel::abort(404));
}
