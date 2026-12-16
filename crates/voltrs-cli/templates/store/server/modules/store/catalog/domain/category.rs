use voltrs::prelude::*;

/// A node of the category tree. `parent_id` is `None` for top-level categories.
#[model]
#[derive(Clone, Debug)]
pub struct Category {
    pub id: String,
    pub parent_id: Option<String>,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub image: Option<String>,
    pub position: i32,
    /// Id in the system the category was imported from.
    pub external_id: Option<String>,
}

/// A category with its children, for menus and the admin tree editor.
#[model]
#[derive(Clone, Debug)]
pub struct CategoryTree {
    pub category: Category,
    pub children: Vec<CategoryTree>,
}

impl CategoryTree {
    /// Builds the forest from a flat list; categories whose parent is missing become roots.
    pub fn build(mut categories: Vec<Category>) -> Vec<CategoryTree> {
        categories.sort_by(|a, b| a.position.cmp(&b.position).then_with(|| a.name.cmp(&b.name)));
        let ids: std::collections::HashSet<String> = categories.iter().map(|c| c.id.clone()).collect();
        let (roots, rest): (Vec<_>, Vec<_>) =
            categories.into_iter().partition(|c| c.parent_id.as_ref().is_none_or(|p| !ids.contains(p)));
        roots.into_iter().map(|root| Self::attach(root, &rest)).collect()
    }

    fn attach(category: Category, pool: &[Category]) -> CategoryTree {
        let children = pool
            .iter()
            .filter(|c| c.parent_id.as_deref() == Some(category.id.as_str()))
            .map(|c| Self::attach(c.clone(), pool))
            .collect();
        CategoryTree { category, children }
    }

    /// Ids of this category and every descendant, so a parent category lists its children's products.
    pub fn subtree_ids(&self) -> Vec<String> {
        let mut ids = vec![self.category.id.clone()];
        for child in &self.children {
            ids.extend(child.subtree_ids());
        }
        ids
    }

    /// Finds a category anywhere in the forest by slug.
    pub fn find<'a>(forest: &'a [CategoryTree], slug: &str) -> Option<&'a CategoryTree> {
        forest
            .iter()
            .find_map(|node| if node.category.slug == slug { Some(node) } else { Self::find(&node.children, slug) })
    }

    /// The categories from a root down to `id`, for breadcrumbs.
    pub fn path(forest: &[CategoryTree], id: &str) -> Vec<Category> {
        for node in forest {
            if node.category.id == id {
                return vec![node.category.clone()];
            }
            let below = Self::path(&node.children, id);
            if !below.is_empty() {
                return std::iter::once(node.category.clone()).chain(below).collect();
            }
        }
        Vec::new()
    }
}
