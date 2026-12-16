//! The 1C:Enterprise exchange endpoint (CommerceML 2): `checkauth`, `init`, `file` and `import` for catalogs,
//! `query` and `success` for orders. 1C uploads files first and asks to import them in a later request, so files
//! wait in `STORE_EXCHANGE_DIR` (default `data/exchange`).

use std::path::PathBuf;

use voltrs::http;
use voltrs::prelude::*;

use super::auth::{SESSION_COOKIE, api_key};
use crate::modules::store::exchange::domain::{ApiKey, ImportReport};
use crate::modules::store::exchange::infrastructure::commerceml::{orders_document, read_catalog, read_offers};
use crate::modules::store::exchange::{ApiKeyService, ImportService};
use crate::modules::store::orders::OrderService;
use crate::modules::store::orders::domain::OrderFilter;
use crate::modules::store::shared::PageQuery;

/// Largest file 1C may send in one request; it splits bigger files.
const FILE_LIMIT: usize = 8 * 1024 * 1024;

#[model]
struct ExchangeQuery {
    #[serde(rename = "type")]
    kind: Option<String>,
    mode: Option<String>,
    filename: Option<String>,
}

fn directory() -> PathBuf {
    std::env::var("STORE_EXCHANGE_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("data/exchange"))
}

/// Keeps only the file name, so `filename=../../x` cannot write outside the exchange directory.
fn file_path(filename: Option<&str>) -> Result<PathBuf> {
    let name = filename.and_then(|f| f.rsplit(['/', '\\']).next()).unwrap_or_default();
    let valid = !name.is_empty()
        && name != "."
        && name != ".."
        && name.chars().all(|c| c.is_alphanumeric() || "._-".contains(c));
    if valid { Ok(directory().join(name)) } else { Err(Error::bad_request("bad filename")) }
}

fn reply(text: impl Into<String>) -> Response {
    typed(text, "text/plain; charset=utf-8")
}

fn typed(text: impl Into<String>, content_type: &'static str) -> Response {
    Response::new(StatusCode::OK, text.into())
        .header(http::header::CONTENT_TYPE, http::HeaderValue::from_static(content_type))
}

fn summary(report: &ImportReport) -> String {
    let mut text =
        format!("success\ncreated {}, updated {}, skipped {}", report.created, report.updated, report.skipped);
    for error in report.errors.iter().take(20) {
        text.push_str(&format!("\n#{}: {}", error.index, error.message));
    }
    text
}

#[get("/api/exchange/1c", guard = api_key)]
async fn onec_get(ctx: Ctx) -> Result<Response> {
    let query: ExchangeQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    match (query.kind.as_deref(), query.mode.as_deref()) {
        (_, Some("checkauth")) => {
            let key: ApiKey = ctx.require_extension()?;
            let token = ctx.state::<ApiKeyService>().start_session(&key).await?;
            Ok(reply(format!("success\n{SESSION_COOKIE}\n{token}")))
        }
        (Some("catalog"), Some("init")) => {
            let dir = directory();
            if dir.exists() {
                tokio::fs::remove_dir_all(&dir).await.map_err(|e| Error::internal(e.to_string()))?;
            }
            tokio::fs::create_dir_all(&dir).await.map_err(|e| Error::internal(e.to_string()))?;
            Ok(reply(format!("zip=no\nfile_limit={FILE_LIMIT}")))
        }
        (Some("sale"), Some("init")) => Ok(reply(format!("zip=no\nfile_limit={FILE_LIMIT}"))),
        (Some("catalog"), Some("import")) => import(&ctx, query.filename.as_deref()).await,
        (Some("sale"), Some("query")) => {
            let filter = OrderFilter::page(PageQuery::new(None, 100));
            let orders = ctx.state::<OrderService>().list(&filter).await?;
            Ok(typed(orders_document(&orders.items), "application/xml; charset=utf-8"))
        }
        (Some("sale"), Some("success")) => Ok(reply("success")),
        _ => Ok(reply("failure\nunknown mode")),
    }
}

/// `mode=file`: appends the body to the named file; 1C sends large files in several parts.
#[post("/api/exchange/1c", guard = api_key)]
async fn onec_post(ctx: Ctx) -> Result<Response> {
    let query: ExchangeQuery = ctx.query().map_err(|_| Error::bad_request("bad query"))?;
    if query.mode.as_deref() != Some("file") {
        return Ok(reply("failure\nunknown mode"));
    }
    let path = file_path(query.filename.as_deref())?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await.map_err(|e| Error::internal(e.to_string()))?;
    }
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .await
        .map_err(|e| Error::internal(e.to_string()))?;
    file.write_all(ctx.body()).await.map_err(|e| Error::internal(e.to_string()))?;
    Ok(reply("success"))
}

async fn import(ctx: &Ctx, filename: Option<&str>) -> Result<Response> {
    let path = file_path(filename)?;
    let xml = tokio::fs::read(&path).await.map_err(|_| Error::bad_request("upload the file first"))?;
    let service = ctx.state::<ImportService>();
    let name = filename.unwrap_or_default();
    let report = if name.starts_with("offers") {
        let file = read_offers(&xml)?;
        service.warehouses(file.warehouses).await?;
        service.offers(file.offers).await?
    } else if name.starts_with("import") {
        let file = read_catalog(&xml)?;
        let mut report = service.categories(file.categories).await?;
        let products = service.products(file.products).await?;
        report.created += products.created;
        report.updated += products.updated;
        report.errors.extend(products.errors);
        report
    } else {
        // Images and other files are kept for the catalog to reference; nothing to import.
        ImportReport::default()
    };
    ctx.revalidate_tag("catalog");
    Ok(reply(summary(&report)))
}
