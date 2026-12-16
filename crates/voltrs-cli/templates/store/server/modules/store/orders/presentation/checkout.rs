use voltrs::prelude::*;

use crate::modules::store::cart::{CartService, CartView, cart_key, current_cart};
use crate::modules::store::orders::application::{CheckoutInput, CheckoutService};
use crate::modules::store::orders::domain::{Address, ShippingMethod};
use crate::modules::store::payments::{PaymentMethod, PaymentRegistry};
use crate::modules::store::shared::visitor;

/// Encrypted cookie naming the last order placed in this browser, so a guest can open its page.
pub const LAST_ORDER_COOKIE: &str = "last_order";

#[model]
struct CheckoutPage {
    cart: CartView,
    shipping_methods: Vec<ShippingMethod>,
    payment_methods: Vec<PaymentMethod>,
    currency: String,
    email: String,
    name: String,
}

#[model]
struct PlaceOrder {
    email: String,
    name: String,
    phone: Option<String>,
    line1: Option<String>,
    line2: Option<String>,
    city: Option<String>,
    postal_code: Option<String>,
    country: Option<String>,
    shipping_method: String,
    payment_method: String,
}

#[loader("/checkout")]
async fn checkout_page(ctx: Ctx) -> Result<CheckoutPage> {
    let (_, cart) = current_cart(&ctx).await?;
    if cart.lines.is_empty() {
        return Err(redirect("/cart"));
    }
    let user = visitor(&ctx).await?;
    Ok(CheckoutPage {
        cart,
        shipping_methods: ShippingMethod::all(),
        payment_methods: ctx.state::<PaymentRegistry>().methods(),
        currency: ctx.state::<CheckoutService>().currency().to_owned(),
        email: user.as_ref().map(|u| u.email.clone()).unwrap_or_default(),
        name: user.map(|u| u.name).unwrap_or_default(),
    })
}

#[action]
async fn place_order(ctx: Ctx, input: PlaceOrder) -> Result<()> {
    let key = cart_key(&ctx, false).await?.ok_or_else(|| Error::bad_request("Your cart is empty"))?;
    let carts = ctx.state::<CartService>();
    let cart = carts.view(&carts.load(&key).await?).await?;
    let user = visitor(&ctx).await?;
    let text = |value: Option<String>| value.unwrap_or_default().trim().to_owned();
    let address = Address {
        name: input.name.trim().to_owned(),
        phone: text(input.phone),
        line1: text(input.line1),
        line2: text(input.line2),
        city: text(input.city),
        postal_code: text(input.postal_code),
        country: text(input.country),
    };
    let origin = ctx
        .header("origin")
        .map(str::to_owned)
        .or_else(|| ctx.header("host").map(|host| format!("http://{host}")))
        .unwrap_or_default();
    let result = ctx
        .state::<CheckoutService>()
        .place(CheckoutInput {
            cart,
            user_id: user.map(|u| u.id),
            email: input.email,
            address,
            shipping_method: input.shipping_method,
            payment_method: input.payment_method,
            origin,
        })
        .await?;
    carts.clear(&key).await?;
    let cookie =
        Cookie::new(LAST_ORDER_COOKIE, result.order.id.clone()).max_age(7 * 24 * 60 * 60).same_site(SameSite::Lax);
    ctx.set_private_cookie(cookie)?;
    ctx.revalidate_path("/cart");
    Err(redirect(&result.redirect))
}
