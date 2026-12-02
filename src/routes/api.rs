use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/hello", async || Json(json!({ "message": "hello from laravel rust" })));
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
}
