use voltrs::prelude::*;

#[model]
struct Dashboard {
    user: Option<String>,
}

/// Reads the request header that `middleware.ts` adds.
#[loader("/dashboard")]
async fn dashboard(ctx: Ctx) -> Result<Dashboard> {
    Ok(Dashboard { user: ctx.header("x-user").map(str::to_owned) })
}

/// Answers before `app/api/[name]/route.ts`.
#[get("/api/rust")]
async fn rust(_ctx: Ctx) -> Json<Value> {
    Json(json!({ "from": "rust" }))
}

/// Ids that `after()` callbacks reported, kept here because every SSR worker has its own JavaScript globals.
static AFTER: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// `?id=` records an id; without it, lists them.
#[get("/api/after-log")]
async fn after_log(ctx: Ctx) -> Json<Value> {
    let mut ids = AFTER.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(id) = ctx.query_param("id") {
        ids.push(id);
    }
    Json(json!({ "ids": *ids }))
}

fn main() {
    App::new()
        .middleware(|ctx: Ctx| async move {
            ctx.set_header("x-rust-middleware", "1");
            None
        })
        .run();
}
