use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};

use crate::modules::store::orders::Order;

/// Writes orders as a CommerceML 2.08 document for 1C's `type=sale&mode=query`.
pub fn orders_document(orders: &[Order]) -> String {
    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    let _ = writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)));
    let root = BytesStart::new("КоммерческаяИнформация").with_attributes([("ВерсияСхемы", "2.08")]);
    let _ = writer.write_event(Event::Start(root.clone()));
    for order in orders {
        document(&mut writer, order);
    }
    let _ = writer.write_event(Event::End(BytesEnd::new("КоммерческаяИнформация")));
    String::from_utf8(writer.into_inner()).unwrap_or_default()
}

fn document(writer: &mut Writer<Vec<u8>>, order: &Order) {
    let date = chrono_date(order.created_at);
    let total = decimal(order.total.minor);
    let _ = writer.write_event(Event::Start(BytesStart::new("Документ")));
    for (name, value) in [
        ("Ид", order.id.as_str()),
        ("Номер", order.number.as_str()),
        ("Дата", date.as_str()),
        ("ХозОперация", "Заказ товара"),
        ("Роль", "Продавец"),
        ("Валюта", order.currency.as_str()),
        ("Сумма", total.as_str()),
        ("Комментарий", order.status.as_str()),
    ] {
        text(writer, name, value);
    }
    let _ = writer.write_event(Event::Start(BytesStart::new("Контрагенты")));
    let _ = writer.write_event(Event::Start(BytesStart::new("Контрагент")));
    text(writer, "Ид", &order.email);
    text(writer, "Наименование", &order.address.name);
    text(writer, "Роль", "Покупатель");
    let _ = writer.write_event(Event::End(BytesEnd::new("Контрагент")));
    let _ = writer.write_event(Event::End(BytesEnd::new("Контрагенты")));
    let _ = writer.write_event(Event::Start(BytesStart::new("Товары")));
    for line in &order.lines {
        let _ = writer.write_event(Event::Start(BytesStart::new("Товар")));
        text(writer, "Ид", &line.variant_id);
        text(writer, "Артикул", &line.sku);
        text(writer, "Наименование", &line.title);
        text(writer, "ЦенаЗаЕдиницу", &decimal(line.unit_price.minor));
        text(writer, "Количество", &line.quantity.to_string());
        text(writer, "Сумма", &decimal(line.total.minor));
        let _ = writer.write_event(Event::End(BytesEnd::new("Товар")));
    }
    let _ = writer.write_event(Event::End(BytesEnd::new("Товары")));
    let _ = writer.write_event(Event::End(BytesEnd::new("Документ")));
}

fn text(writer: &mut Writer<Vec<u8>>, name: &str, value: &str) {
    let _ = writer.write_event(Event::Start(BytesStart::new(name)));
    let _ = writer.write_event(Event::Text(BytesText::new(value)));
    let _ = writer.write_event(Event::End(BytesEnd::new(name)));
}

fn decimal(minor: i64) -> String {
    format!("{}.{:02}", minor / 100, minor % 100)
}

/// Unix seconds to the `YYYY-MM-DD` date CommerceML expects, in UTC.
fn chrono_date(unix: i64) -> String {
    chrono::DateTime::from_timestamp(unix, 0).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}
