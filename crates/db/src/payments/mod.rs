//! Payment transactions over Django's tables
//! (`payment_transactionitem`, `payment_transactionevent`).
//!
//! Mirrors `saleor/payment/`:
//! - amounts derive from events via the exact recalculation
//!   (`transaction_item_calculations.py` port in `core::payments`);
//! - creation is idempotent on `(app_identifier, idempotency_key)`
//!   (Django's `unique_transaction_idempotency`);
//! - events are idempotent on `(transaction_id, idempotency_key)`, PLUS
//!   Saleor's `deduplicate_event` port: same `(transaction_id,
//!   psp_reference, type)` with the same amount is an already-processed
//!   replay; with a different amount it records a (math-excluded) failure
//!   event and errors — PSP double-delivery can never fork the buckets;
//! - a second `authorization_success` on one transaction is rejected
//!   (`ALREADY_EXISTS`, Django: use `AUTHORIZATION_ADJUSTMENT`);
//! - writes serialize on the transaction row (`FOR UPDATE`), so concurrent
//!   callbacks can't double-settle;
//! - order `authorize_status`/`charge_status` refresh from coverage
//!   (full/partial/none) after every mutation.

pub mod common;
pub mod events;
pub mod gateway;
pub mod legacy;
pub mod transaction;

pub use common::*;
pub use events::*;
pub use gateway::*;
pub use legacy::*;
pub use transaction::*;
