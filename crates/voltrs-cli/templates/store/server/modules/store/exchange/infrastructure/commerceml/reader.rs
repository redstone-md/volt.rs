use voltrs::prelude::*;

use super::element::Element;
use crate::modules::store::catalog::domain::Attribute;
use crate::modules::store::exchange::domain::{
    CategoryRecord, OfferRecord, ProductRecord, VariantRecord, WarehouseRecord,
};

/// What `import.xml` holds: groups (parents first) and products.
pub struct CatalogFile {
    pub categories: Vec<CategoryRecord>,
    pub products: Vec<ProductRecord>,
}

/// What `offers.xml` holds: warehouses, then prices and stock per offer.
pub struct OffersFile {
    pub warehouses: Vec<WarehouseRecord>,
    pub offers: Vec<OfferRecord>,
}

pub fn read_catalog(xml: &[u8]) -> Result<CatalogFile> {
    let root = Element::parse(xml)?;
    let mut categories = Vec::new();
    if let Some(groups) = root.at(&["Классификатор", "Группы"]) {
        collect_groups(groups, None, &mut categories);
    }
    let products = root
        .at(&["Каталог", "Товары"])
        .map(|goods| goods.children("Товар").filter_map(product).collect())
        .unwrap_or_default();
    Ok(CatalogFile { categories, products })
}

/// Flattens nested `Группа` elements, parents before children, so the import can resolve every parent.
fn collect_groups(groups: &Element, parent: Option<&str>, out: &mut Vec<CategoryRecord>) {
    for group in groups.children("Группа") {
        let (Some(id), Some(name)) = (group.text_of("Ид"), group.text_of("Наименование")) else {
            continue;
        };
        out.push(CategoryRecord {
            external_id: id.clone(),
            parent_external_id: parent.map(str::to_owned),
            name,
            slug: None,
        });
        if let Some(children) = group.child("Группы") {
            collect_groups(children, Some(&id), out);
        }
    }
}

fn product(item: &Element) -> Option<ProductRecord> {
    let id = item.text_of("Ид")?;
    let title = item.text_of("Наименование")?;
    let sku = item.text_of("Артикул").unwrap_or_else(|| id.clone());
    let status = (item.attribute("Статус") == Some("Удален")).then(|| "archived".to_owned());
    let attributes = item
        .child("ЗначенияРеквизитов")
        .map(|values| {
            values
                .children("ЗначениеРеквизита")
                .filter_map(|v| {
                    Some(Attribute {
                        name: v.text_of("Наименование")?, value: v.text_of("Значение")?
                    })
                })
                .filter(|a| !a.name.starts_with("ВидНоменклатуры") && !a.name.starts_with("ТипНоменклатуры"))
                .collect()
        })
        .unwrap_or_default();
    Some(ProductRecord {
        category_external_id: item.child("Группы").and_then(|g| g.text_of("Ид")),
        description: item.text_of("Описание"),
        brand: item.child("Изготовитель").and_then(|m| m.text_of("Наименование")).or_else(|| item.text_of("Бренд")),
        images: Some(item.children("Картинка").map(|p| p.text.trim().to_owned()).filter(|p| !p.is_empty()).collect()),
        attributes: Some(attributes),
        status,
        slug: None,
        // Prices arrive in offers.xml; the product starts with a variant priced at zero.
        variants: vec![VariantRecord {
            external_id: Some(id.clone()),
            sku,
            title: None,
            price: 0,
            compare_at_price: None,
        }],
        external_id: id,
        title,
    })
}

pub fn read_offers(xml: &[u8]) -> Result<OffersFile> {
    let root = Element::parse(xml)?;
    let package = root.child("ПакетПредложений").ok_or_else(|| Error::bad_request("no ПакетПредложений"))?;
    let warehouses = package
        .child("Склады")
        .map(|list| {
            list.children("Склад")
                .enumerate()
                .filter_map(|(index, w)| {
                    let id = w.text_of("Ид")?;
                    Some(WarehouseRecord {
                        code: format!("1C-{}", index + 1),
                        name: w.text_of("Наименование").unwrap_or_else(|| id.clone()),
                        address: w.child("Адрес").and_then(|a| a.text_of("Представление")),
                        priority: Some(index as i32 + 1),
                        external_id: id,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let offers = package
        .child("Предложения")
        .map(|list| list.children("Предложение").filter_map(offer).collect())
        .unwrap_or_default();
    Ok(OffersFile { warehouses, offers })
}

/// An offer id is `<product id>` or `<product id>#<characteristic id>`.
fn offer(item: &Element) -> Option<OfferRecord> {
    let id = item.text_of("Ид")?;
    let product_id = id.split('#').next().unwrap_or(&id).to_owned();
    let price = item.at(&["Цены", "Цена"]).and_then(|p| p.text_of("ЦенаЗаЕдиницу")).and_then(|p| minor_units(&p));
    let stock = item
        .children("Склад")
        .filter_map(|s| Some((s.attribute("ИдСклада")?.to_owned(), parse_quantity(s.attribute("КоличествоНаСкладе")?))))
        .collect();
    Some(OfferRecord {
        product_external_id: product_id,
        sku: item.text_of("Артикул"),
        title: item.text_of("Наименование").unwrap_or_default(),
        variant_external_id: id,
        price,
        stock,
    })
}

/// "1234.5" or "1234,50" to minor units.
fn minor_units(text: &str) -> Option<i64> {
    let normalized = text.replace([' ', '\u{a0}'], "").replace(',', ".");
    let (whole, fraction) = normalized.split_once('.').unwrap_or((&normalized, "0"));
    let cents: i64 = format!("{fraction:0<2}").get(..2)?.parse().ok()?;
    Some(whole.parse::<i64>().ok()? * 100 + cents)
}

fn parse_quantity(text: &str) -> i64 {
    text.replace(',', ".").parse::<f64>().map(|q| q.floor() as i64).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_offers_with_prices_and_stock_per_warehouse() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<КоммерческаяИнформация ВерсияСхемы="2.08"><ПакетПредложений>
  <Склады><Склад><Ид>w1</Ид><Наименование>Москва</Наименование></Склад></Склады>
  <Предложения><Предложение><Ид>p1#c1</Ид><Наименование>Кеды, 42</Наименование>
    <Цены><Цена><ЦенаЗаЕдиницу>4 990,50</ЦенаЗаЕдиницу></Цена></Цены>
    <Склад ИдСклада="w1" КоличествоНаСкладе="7"/></Предложение></Предложения>
</ПакетПредложений></КоммерческаяИнформация>"#;
        let file = read_offers(xml.as_bytes()).unwrap();
        assert_eq!(file.warehouses[0].name, "Москва");
        let offer = &file.offers[0];
        assert_eq!((offer.product_external_id.as_str(), offer.price), ("p1", Some(499_050)));
        assert_eq!(offer.stock, [("w1".to_owned(), 7)]);
    }
}
