use std::collections::HashMap;
use std::sync::Mutex;

use voltrs::prelude::*;

/// Upper bound on tracked slugs, so arbitrary slugs cannot grow memory without limit.
const MAX_POSTS: usize = 1_000;

#[model]
struct Likes {
    slug: String,
    count: u64,
}

#[model]
struct LikePost {
    slug: String,
}

/// Like counters per post slug. Replace with a database to keep them across restarts.
#[derive(Default)]
struct LikeStore {
    counts: Mutex<HashMap<String, u64>>,
}

impl LikeStore {
    fn count(&self, slug: &str) -> Result<u64> {
        Ok(self.counts.lock().map_err(|_| Error::internal("like store poisoned"))?.get(slug).copied().unwrap_or(0))
    }

    fn like(&self, slug: &str) -> Result<u64> {
        let mut counts = self.counts.lock().map_err(|_| Error::internal("like store poisoned"))?;
        if !counts.contains_key(slug) && counts.len() >= MAX_POSTS {
            return Err(Error::bad_request("too many posts"));
        }
        let count = counts.entry(slug.to_owned()).or_default();
        *count += 1;
        Ok(*count)
    }
}

fn valid_slug(slug: &str) -> Result<&str> {
    let valid = !slug.is_empty()
        && slug.len() <= 80
        && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if valid { Ok(slug) } else { Err(Error::validation([("slug", "lowercase letters, digits and dashes only")])) }
}

#[get("/api/likes/[slug]")]
async fn likes(ctx: Ctx) -> Result<Json<Likes>> {
    let slug = valid_slug(ctx.param("slug").unwrap_or_default())?;
    Ok(Json(Likes { slug: slug.to_owned(), count: ctx.state::<LikeStore>().count(slug)? }))
}

#[action]
async fn like_post(ctx: Ctx, input: LikePost) -> Result<Likes> {
    let slug = valid_slug(&input.slug)?;
    let count = ctx.state::<LikeStore>().like(slug)?;
    Ok(Likes { slug: slug.to_owned(), count })
}

fn main() {
    App::new().state(LikeStore::default()).run();
}
