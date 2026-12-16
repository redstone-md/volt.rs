//! CommerceML 2, the exchange format of 1C:Enterprise and most Russian ERPs. `import.xml` carries groups and
//! products, `offers.xml` carries warehouses, prices and stock; orders go back as a `КоммерческаяИнформация`
//! document of `Документ` elements.

mod element;
mod orders;
mod reader;

pub use orders::orders_document;
pub use reader::{read_catalog, read_offers};
