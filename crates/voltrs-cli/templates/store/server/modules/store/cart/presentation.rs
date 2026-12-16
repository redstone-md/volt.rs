use voltrs::prelude::*;

use super::{CartService, CartView};
use crate::modules::store::shared::{StoreSettings, new_id, visitor};

/// Encrypted cookie holding a visitor's cart id.
const CART_COOKIE: &str = "cart";

#[model]
pub struct AddToCart {
    pub variant_id: String,
    pub quantity: Option<u32>,
}

#[model]
pub struct UpdateCartLine {
    pub variant_id: String,
    pub quantity: u32,
}

#[model]
pub struct CartCount {
    pub count: u32,
}

/// The cart key of this request. Signed-in customers use their account's cart, and a guest cart left in the cookie
/// is merged into it on the first request after sign-in. `create` sets a guest cookie when there is none.
pub async fn cart_key(ctx: &Ctx, create: bool) -> Result<Option<String>> {
    let guest = ctx.private_cookie(CART_COOKIE);
    if let Some(user) = visitor(ctx).await? {
        let key = format!("user:{}", user.id);
        if let Some(guest) = guest {
            ctx.state::<CartService>().merge(&format!("guest:{guest}"), &key).await?;
            ctx.set_cookie(Cookie::removal(CART_COOKIE));
        }
        return Ok(Some(key));
    }
    match guest {
        Some(id) => Ok(Some(format!("guest:{id}"))),
        None if create => {
            let id = new_id();
            let cookie = Cookie::new(CART_COOKIE, id.clone())
                .max_age(30 * 24 * 60 * 60)
                .secure(!cfg!(debug_assertions))
                .same_site(SameSite::Lax);
            ctx.set_private_cookie(cookie)?;
            Ok(Some(format!("guest:{id}")))
        }
        None => Ok(None),
    }
}

/// The priced cart of this request, empty when there is none.
pub async fn current_cart(ctx: &Ctx) -> Result<(Option<String>, CartView)> {
    let Some(key) = cart_key(ctx, false).await? else { return Ok((None, CartView::default())) };
    let service = ctx.state::<CartService>();
    let cart = service.load(&key).await?;
    Ok((Some(key), service.view(&cart).await?))
}

#[model]
struct CartPage {
    cart: CartView,
    currency: String,
}

#[loader("/cart")]
async fn cart_page(ctx: Ctx) -> Result<CartPage> {
    Ok(CartPage { cart: current_cart(&ctx).await?.1, currency: ctx.state::<StoreSettings>().currency.clone() })
}

#[action]
async fn add_to_cart(ctx: Ctx, input: AddToCart) -> Result<CartCount> {
    let key = cart_key(&ctx, true).await?.ok_or_else(|| Error::internal("cart unavailable"))?;
    let cart = ctx.state::<CartService>().add(&key, &input.variant_id, input.quantity.unwrap_or(1)).await?;
    ctx.revalidate_path("/cart");
    Ok(CartCount { count: cart.count() })
}

#[action]
async fn update_cart_line(ctx: Ctx, input: UpdateCartLine) -> Result<CartCount> {
    let Some(key) = cart_key(&ctx, false).await? else { return Ok(CartCount { count: 0 }) };
    let cart = ctx.state::<CartService>().set(&key, &input.variant_id, input.quantity).await?;
    ctx.revalidate_path("/cart");
    Ok(CartCount { count: cart.count() })
}

/// Item count for the header badge; read by the client after navigation, so pages stay cacheable.
#[get("/api/cart/count")]
async fn cart_count(ctx: Ctx) -> Result<Json<CartCount>> {
    let (_, view) = current_cart(&ctx).await?;
    Ok(Json(CartCount { count: view.count }))
}
