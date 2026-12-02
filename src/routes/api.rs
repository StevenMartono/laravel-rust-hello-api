use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::users;

pub fn routes(route: &mut Router) {
    route.get("/hello", async || Json(json!({ "message": "hello from laravel rust" })));
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.prefix("/users").group(|route| {
        route.get("/", users::index);
        route.post("/", users::store);
        route.get("/{user}", users::show);
        route.put("/{user}", users::update);
        route.delete("/{user}", users::destroy);
    });
}
