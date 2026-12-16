/// `(id, parent id, name)`, parents first.
pub const CATEGORIES: &[(&str, Option<&str>, &str)] = &[
    ("apparel", None, "Apparel"),
    ("t-shirts", Some("apparel"), "T-shirts"),
    ("hoodies", Some("apparel"), "Hoodies"),
    ("footwear", None, "Footwear"),
    ("sneakers", Some("footwear"), "Sneakers"),
    ("accessories", None, "Accessories"),
    ("bags", Some("accessories"), "Bags"),
    ("caps", Some("accessories"), "Caps"),
    ("home", None, "Home"),
    ("mugs", Some("home"), "Mugs"),
];

pub struct DemoProduct {
    pub sku: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub brand: &'static str,
    pub description: &'static str,
    /// Minor units.
    pub price: i64,
    pub compare_at: Option<i64>,
    pub sizes: &'static [&'static str],
    pub attributes: &'static [(&'static str, &'static str)],
}

const SHIRT: &[&str] = &["S", "M", "L", "XL"];
const SHOE: &[&str] = &["40", "41", "42", "43", "44"];
const COTTON: &[(&str, &str)] = &[("Material", "100% organic cotton"), ("Fit", "Regular")];
const FLEECE: &[(&str, &str)] = &[("Material", "Brushed fleece, 380 g/m²"), ("Fit", "Relaxed")];
const SHOE_SPEC: &[(&str, &str)] = &[("Upper", "Recycled knit"), ("Sole", "Natural rubber")];
const BAG_SPEC: &[(&str, &str)] = &[("Material", "Waxed canvas"), ("Volume", "18 l")];
const MUG_SPEC: &[(&str, &str)] = &[("Volume", "350 ml"), ("Dishwasher safe", "Yes")];

/// Prices are `(price, compare-at price)` in minor units.
const fn product(
    sku: &'static str,
    category: &'static str,
    title: &'static str,
    brand: &'static str,
    (price, compare_at): (i64, Option<i64>),
    sizes: &'static [&'static str],
    attributes: &'static [(&'static str, &'static str)],
) -> DemoProduct {
    DemoProduct { sku, category, title, brand, description: DESCRIPTION, price, compare_at, sizes, attributes }
}

const DESCRIPTION: &str = "Made in small batches and built to last. Demo product seeded by the store template: edit it in the admin panel or replace the catalog through the exchange API.";

pub const PRODUCTS: &[DemoProduct] = &[
    product("TS-ARC", "t-shirts", "Arc Logo Tee", "Volt Supply", (2_900, None), SHIRT, COTTON),
    product("TS-GRID", "t-shirts", "Grid Pocket Tee", "Volt Supply", (3_200, Some(3_900)), SHIRT, COTTON),
    product("TS-WAVE", "t-shirts", "Waveform Tee", "Northbound", (3_400, None), SHIRT, COTTON),
    product("TS-MONO", "t-shirts", "Mono Heavy Tee", "Northbound", (3_800, None), SHIRT, COTTON),
    product("TS-LOOP", "t-shirts", "Loop Long Sleeve", "Field & Co", (4_200, Some(4_900)), SHIRT, COTTON),
    product("HD-CORE", "hoodies", "Core Hoodie", "Volt Supply", (7_900, None), SHIRT, FLEECE),
    product("HD-ZIP", "hoodies", "Zip Track Hoodie", "Northbound", (8_900, Some(10_900)), SHIRT, FLEECE),
    product("HD-HALF", "hoodies", "Half-Zip Fleece", "Field & Co", (9_400, None), SHIRT, FLEECE),
    product("HD-CREW", "hoodies", "Crew Sweatshirt", "Volt Supply", (6_900, None), SHIRT, FLEECE),
    product("SN-PULSE", "sneakers", "Pulse Runner", "Stride Lab", (12_900, None), SHOE, SHOE_SPEC),
    product("SN-DRIFT", "sneakers", "Drift Low", "Stride Lab", (11_500, Some(13_900)), SHOE, SHOE_SPEC),
    product("SN-COURT", "sneakers", "Court Classic", "Northbound", (9_900, None), SHOE, SHOE_SPEC),
    product("SN-TRAIL", "sneakers", "Trail Grip", "Field & Co", (14_900, None), SHOE, SHOE_SPEC),
    product("BG-DAY", "bags", "Daypack 18", "Field & Co", (8_900, None), &[], BAG_SPEC),
    product("BG-TOTE", "bags", "Market Tote", "Volt Supply", (3_900, None), &[], BAG_SPEC),
    product("BG-SLING", "bags", "Sling Pouch", "Northbound", (4_900, Some(5_900)), &[], BAG_SPEC),
    product("BG-ROLL", "bags", "Rolltop Backpack", "Field & Co", (12_900, None), &[], BAG_SPEC),
    product("CP-SIX", "caps", "Six-Panel Cap", "Volt Supply", (2_900, None), &[], COTTON),
    product("CP-CAMP", "caps", "Camp Cap", "Northbound", (3_200, None), &[], COTTON),
    product("CP-BEAN", "caps", "Rib Beanie", "Field & Co", (2_500, Some(2_900)), &[], COTTON),
    product("MG-ARC", "mugs", "Arc Mug", "Volt Supply", (1_800, None), &[], MUG_SPEC),
    product("MG-SPK", "mugs", "Speckle Mug", "Field & Co", (2_200, None), &[], MUG_SPEC),
    product("MG-TRV", "mugs", "Travel Tumbler", "Northbound", (2_900, Some(3_400)), &[], MUG_SPEC),
    product("MG-DUO", "mugs", "Espresso Duo", "Volt Supply", (2_600, None), &[], MUG_SPEC),
];
