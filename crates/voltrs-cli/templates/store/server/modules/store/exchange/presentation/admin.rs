use voltrs::prelude::*;

use crate::auth::presentation::guards::{admin, signed_in};
use crate::modules::store::exchange::ApiKeyService;
use crate::modules::store::exchange::application::CreatedKey;
use crate::modules::store::exchange::domain::ApiKey;
use crate::modules::store::shared::WithViewer;

#[model]
struct ExchangePage {
    keys: Vec<ApiKey>,
}

#[model]
struct NewKey {
    name: String,
}

#[model]
struct KeyId {
    id: String,
}

#[loader("/admin/exchange", guard = signed_in, guard = admin)]
async fn exchange_page(ctx: Ctx) -> Result<WithViewer<ExchangePage>> {
    let data = exchange_page_data(&ctx).await?;
    WithViewer::new(&ctx, data)
}

async fn exchange_page_data(ctx: &Ctx) -> Result<ExchangePage> {
    Ok(ExchangePage { keys: ctx.state::<ApiKeyService>().list().await? })
}

/// Returns the secret once; it cannot be read again.
#[action(guard = signed_in, guard = admin)]
async fn create_api_key(ctx: Ctx, input: NewKey) -> Result<CreatedKey> {
    let created = ctx.state::<ApiKeyService>().create(&input.name).await?;
    ctx.revalidate_path("/admin/exchange");
    Ok(created)
}

#[action(guard = signed_in, guard = admin)]
async fn revoke_api_key(ctx: Ctx, input: KeyId) -> Result<()> {
    ctx.state::<ApiKeyService>().revoke(&input.id).await?;
    ctx.revalidate_path("/admin/exchange");
    Ok(())
}
