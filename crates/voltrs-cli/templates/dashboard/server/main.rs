mod orders;

use voltrs::prelude::*;

use orders::store::OrderStore;

#[get("/api/health")]
async fn health() -> Json<Value> {
    Json(json!({ "ok": true }))
}

fn main() {
    App::new().state(OrderStore::seeded()).run();
}
