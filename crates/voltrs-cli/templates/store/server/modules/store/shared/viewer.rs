use voltrs::prelude::*;

use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, resolve};

/// The signed-in user on a public page, or `None` for a guest.
pub async fn visitor(ctx: &Ctx) -> Result<Option<User>> {
    Ok(resolve(ctx).await?.map(|(_, user)| user))
}

/// Data of a page under the admin or account layout: the layout reads `viewer`, the page reads the rest.
#[model]
pub struct WithViewer<T> {
    pub viewer: User,
    #[serde(flatten)]
    pub page: T,
}

impl<T> WithViewer<T> {
    /// Wraps a page's data for a loader that ran the `signed_in` guard.
    pub fn new(ctx: &Ctx, page: T) -> Result<Self> {
        Ok(Self { viewer: current_user(ctx)?, page })
    }
}
