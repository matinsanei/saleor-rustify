//! Enterprise CRM & Customer Experience Module (Reviews, Wallet, Helpdesk, RFM).

pub mod analytics;
pub mod reviews;
pub mod schema;
pub mod tickets;
pub mod wallet;

pub use analytics::*;
pub use reviews::*;
pub use schema::apply_crm_migrations;
pub use tickets::*;
pub use wallet::*;
