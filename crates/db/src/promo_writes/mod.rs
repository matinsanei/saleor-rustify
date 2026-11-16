//! Promotion + voucher writes (Django `discount` mutations parity).
//!
//! Django references (`saleor/graphql/discount/mutations/`):
//! - promotions own UUID pks; rules link channels via
//!   `discount_promotionrule_channels`, gifts via `..._gifts`, explicit
//!   variants via `..._variants`;
//! - voucher `type` is inferred (catalogue assigned → SPECIFIC_PRODUCT,
//!   else ENTIRE_ORDER) — the 3.23 input carries no type field;
//! - voucher codes live in `discount_vouchercode` (many per voucher);
//! - deletes cascade through rule/catalogue/listing/code rows (Django's
//!   collector; no DB cascades here, so explicit).

pub mod common;
pub mod promotion;
pub mod rule;
pub mod voucher;

// Re-exports for 100% backward compatibility with existing callers.
pub use common::{
    catalogue_predicate_json, infer_voucher_type, ChannelListingInput,
};
pub use promotion::{
    bulk_delete_promotions, create_promotion, create_sale_as_promotion, delete_promotion,
    sale_catalogues, sale_channel_listing, sale_rule_id, update_promotion,
};
pub use rule::{create_rule, delete_rule, update_rule, NewRule, UpdateRule};
pub use voucher::{
    bulk_delete_vouchers, create_voucher, delete_voucher, delete_voucher_codes,
    update_voucher, voucher_catalogues, voucher_channel_listings, NewVoucher, UpdateVoucher,
};
