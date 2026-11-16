//! Common utilities, errors and predicate converters for discount writes.

use rust_decimal::Decimal;
use serde_json::{json, Value};

use crate::DbError;

pub(crate) fn fail(msg: impl Into<String>) -> DbError {
    DbError::App(format!("promotion error: {}", msg.into()))
}

#[derive(Default, Clone)]
pub struct ChannelListingInput {
    pub channel_id: i32,
    pub discount_value: Decimal,
    pub min_spent: Option<Decimal>,
}

/// Infer the voucher type from catalogue assignment (3.23 has no type input).
pub fn infer_voucher_type(
    products: usize,
    variants: usize,
    categories: usize,
    collections: usize,
) -> String {
    if products + variants + categories + collections > 0 {
        "specific_product".to_string()
    } else {
        "entire_order".to_string()
    }
}

/// Catalogue predicate in engine shape, shared by sales + rules.
pub fn catalogue_predicate_json(
    products: &[i32],
    variants: &[i32],
    categories: &[i32],
    collections: &[i32],
) -> Value {
    use base64::Engine;
    let gid = |kind: &str, pk: i32| {
        base64::engine::general_purpose::STANDARD.encode(format!("{kind}:{pk}"))
    };
    let mut slots = serde_json::Map::new();
    if !products.is_empty() {
        slots.insert(
            "productPredicate".to_string(),
            json!({"ids": products.iter().map(|p| gid("Product", *p)).collect::<Vec<_>>()}),
        );
    }
    if !variants.is_empty() {
        slots.insert(
            "variantPredicate".to_string(),
            json!({"ids": variants.iter().map(|v| gid("ProductVariant", *v)).collect::<Vec<_>>()}),
        );
    }
    if !categories.is_empty() {
        slots.insert(
            "categoryPredicate".to_string(),
            json!({"ids": categories.iter().map(|c| gid("Category", *c)).collect::<Vec<_>>()}),
        );
    }
    if !collections.is_empty() {
        slots.insert(
            "collectionPredicate".to_string(),
            json!({"ids": collections.iter().map(|c| gid("Collection", *c)).collect::<Vec<_>>()}),
        );
    }
    if slots.is_empty() {
        json!({})
    } else {
        Value::Object(slots)
    }
}

/// Decode a catalogue predicate back to pk lists (for catalogue merges).
pub(crate) fn predicate_ids(pred: &Value) -> (Vec<i32>, Vec<i32>, Vec<i32>, Vec<i32>) {
    use base64::Engine;
    let mut out = (vec![], vec![], vec![], vec![]);
    let slots = [
        ("productPredicate", 0),
        ("variantPredicate", 1),
        ("categoryPredicate", 2),
        ("collectionPredicate", 3),
    ];
    for (key, idx) in slots {
        if let Some(ids) = pred.get(key).and_then(|v| v.get("ids")).and_then(|v| v.as_array()) {
            for gid in ids.iter().filter_map(|v| v.as_str()) {
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(gid) {
                    if let Ok(s) = String::from_utf8(bytes) {
                        if let Some((_, pk)) = s.split_once(':') {
                            if let Ok(n) = pk.parse::<i32>() {
                                match idx {
                                    0 => out.0.push(n),
                                    1 => out.1.push(n),
                                    2 => out.2.push(n),
                                    _ => out.3.push(n),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out.0.sort_unstable();
    out.0.dedup();
    out.1.sort_unstable();
    out.1.dedup();
    out.2.sort_unstable();
    out.2.dedup();
    out.3.sort_unstable();
    out.3.dedup();
    out
}
