//! Catalog writes — Saleor dashboard mutations (`productUpdate/Delete`,
//! `productVariantCreate/Update/Delete`, channel listings, stocks,
//! category/collection CRUD) executed against the Django tables.
//!
//! Delete order mirrors Django's collector (FK-safe, no DB cascades):
//! order lines `SET NULL` their variant, checkout lines are deleted,
//! translations/listings/stocks/media/m2m rows go before their owners.
//! Reads stay in `catalog.rs`; this module only mutates.

pub mod category;
pub mod collection;
pub mod common;
pub mod media;
pub mod product;
pub mod product_type;
pub mod variant;

pub use category::*;
pub use collection::*;
pub use common::*;
pub use media::*;
pub use product::*;
pub use product_type::*;
pub use variant::*;
