//! Staff/customer users, addresses, events, one-time tokens, login
//! throttling — Django `saleor/account` + `saleor/graphql/account` parity.
//!
//! Guard doctrine (Django `UserDeleteMixin`, `StaffUpdate`, `utils.py`):
//! - never delete/deactivate yourself, never touch superusers (unless you
//!   are one — even then self-delete is refused),
//! - customer mutations refuse staff targets and vice versa,
//! - every deactivation/deletion/group change must leave ≥1 active staff
//!   holding `manage_staff` (last-manageable guard),
//! - non-superusers can only manage in-scope users/groups/permissions.
//! All multi-row flows run in one transaction; FKs are DEFERRABLE with no
//! DB cascades, so deletes spell out the collector order manually.

pub mod address;
pub mod common;
pub mod event;
pub mod group;
pub mod notification;
pub mod security;
pub mod user;

pub use address::*;
pub use common::*;
pub use event::*;
pub use group::*;
pub use notification::*;
pub use security::*;
pub use user::*;
