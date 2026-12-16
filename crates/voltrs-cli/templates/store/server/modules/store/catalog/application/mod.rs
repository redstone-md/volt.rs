mod browse;
mod manage;

pub use browse::{Listing, ListingFilter};
pub use manage::{CategoryInput, ProductInput, VariantInput};

use std::sync::Arc;

use super::domain::CatalogRepository;

/// Use cases of the catalog. Registered as app state; loaders and actions call it.
#[derive(Clone)]
pub struct CatalogService {
    repo: Arc<dyn CatalogRepository>,
}

impl CatalogService {
    pub fn new(repo: Arc<dyn CatalogRepository>) -> Self {
        Self { repo }
    }

    /// The repository, for other domains that read variants and prices.
    pub fn repo(&self) -> &dyn CatalogRepository {
        self.repo.as_ref()
    }
}
