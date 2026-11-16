//! Enterprise CRM & Customer Experience Domain Models and Invariants.
//!
//! Provides domain logic for:
//! 1. Product Reviews, Ratings & Verified-Buyer validations.
//! 2. Customer Digital Wallet, Ledger Transactions & Overdraft Protections.
//! 3. Omnichannel Support Helpdesk / Tickets Lifecycle State Machine.
//! 4. Customer 360 RFM (Recency, Frequency, Monetary) Segmentation Intelligence.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, Result};

// ============================================================================
// 1. Product Reviews & Ratings
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewStatus {
    Pending,
    Approved,
    Rejected,
}

impl ReviewStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::Approved => "APPROVED",
            Self::Rejected => "REJECTED",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "PENDING" => Some(Self::Pending),
            "APPROVED" => Some(Self::Approved),
            "REJECTED" => Some(Self::Rejected),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductReviewDomain {
    pub id: Uuid,
    pub product_id: i32,
    pub user_id: Option<i32>,
    pub user_email: String,
    pub user_name: String,
    pub rating: i16,
    pub title: Option<String>,
    pub content: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub is_verified_buyer: bool,
    pub status: ReviewStatus,
    pub admin_reply: Option<String>,
    pub admin_reply_at: Option<DateTime<Utc>>,
    pub likes_count: i32,
    pub dislikes_count: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl ProductReviewDomain {
    pub fn validate(&self) -> Result<()> {
        if self.product_id <= 0 {
            return Err(DomainError::Validation {
                field: "product_id".into(),
                message: "product_id must be a positive integer".into(),
            });
        }
        if !(1..=5).contains(&self.rating) {
            return Err(DomainError::Validation {
                field: "rating".into(),
                message: "rating must be between 1 and 5 stars".into(),
            });
        }
        if self.content.trim().is_empty() {
            return Err(DomainError::Validation {
                field: "content".into(),
                message: "review content cannot be empty".into(),
            });
        }
        if self.user_email.trim().is_empty() {
            return Err(DomainError::Validation {
                field: "user_email".into(),
                message: "user_email cannot be empty".into(),
            });
        }
        Ok(())
    }
}

// ============================================================================
// 2. Customer Digital Wallet & Ledger Transactions
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WalletTransactionType {
    Deposit,
    OrderRefund,
    Cashback,
    Purchase,
    Withdrawal,
    Adjustment,
}

impl WalletTransactionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Deposit => "DEPOSIT",
            Self::OrderRefund => "ORDER_REFUND",
            Self::Cashback => "CASHBACK",
            Self::Purchase => "PURCHASE",
            Self::Withdrawal => "WITHDRAWAL",
            Self::Adjustment => "ADJUSTMENT",
        }
    }

    pub fn is_credit(&self) -> bool {
        matches!(self, Self::Deposit | Self::OrderRefund | Self::Cashback)
    }

    pub fn is_debit(&self) -> bool {
        matches!(self, Self::Purchase | Self::Withdrawal)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletDomain {
    pub id: Uuid,
    pub user_id: i32,
    pub balance: Decimal,
    pub currency: String,
    pub is_frozen: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl WalletDomain {
    pub fn can_debit(&self, amount: Decimal) -> Result<()> {
        if self.is_frozen {
            return Err(DomainError::Validation {
                field: "wallet".into(),
                message: "wallet is frozen and cannot be debited".into(),
            });
        }
        if amount <= Decimal::ZERO {
            return Err(DomainError::Validation {
                field: "amount".into(),
                message: "debit amount must be positive".into(),
            });
        }
        if self.balance < amount {
            return Err(DomainError::Validation {
                field: "balance".into(),
                message: format!(
                    "insufficient wallet balance: available {}, requested {}",
                    self.balance, amount
                ),
            });
        }
        Ok(())
    }

    pub fn apply_transaction(&mut self, tx_type: WalletTransactionType, amount: Decimal) -> Result<()> {
        if amount <= Decimal::ZERO {
            return Err(DomainError::Validation {
                field: "amount".into(),
                message: "transaction amount must be strictly positive".into(),
            });
        }
        match tx_type {
            WalletTransactionType::Deposit
            | WalletTransactionType::OrderRefund
            | WalletTransactionType::Cashback => {
                self.balance += amount;
            }
            WalletTransactionType::Purchase | WalletTransactionType::Withdrawal => {
                self.can_debit(amount)?;
                self.balance -= amount;
            }
            WalletTransactionType::Adjustment => {
                // Adjustment can be positive or negative depending on context, handled by caller
                self.balance += amount;
            }
        }
        self.updated_at = Utc::now();
        Ok(())
    }
}

// ============================================================================
// 3. Omnichannel Support Helpdesk / Tickets
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TicketStatus {
    Open,
    InProgress,
    WaitingForCustomer,
    Resolved,
    Closed,
}

impl TicketStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::InProgress => "IN_PROGRESS",
            Self::WaitingForCustomer => "WAITING_FOR_CUSTOMER",
            Self::Resolved => "RESOLVED",
            Self::Closed => "CLOSED",
        }
    }

    pub fn can_transition_to(&self, next: TicketStatus) -> bool {
        match self {
            Self::Closed => next == Self::Open, // can reopen closed ticket
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TicketPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl TicketPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
            Self::Urgent => "URGENT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TicketDepartment {
    Support,
    Billing,
    Technical,
    Returns,
}

impl TicketDepartment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Support => "SUPPORT",
            Self::Billing => "BILLING",
            Self::Technical => "TECHNICAL",
            Self::Returns => "RETURNS",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TicketDomain {
    pub id: Uuid,
    pub ticket_number: String,
    pub user_id: i32,
    pub order_id: Option<Uuid>,
    pub subject: String,
    pub priority: TicketPriority,
    pub status: TicketStatus,
    pub department: TicketDepartment,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TicketDomain {
    pub fn validate(&self) -> Result<()> {
        if self.subject.trim().is_empty() {
            return Err(DomainError::Validation {
                field: "subject".into(),
                message: "ticket subject cannot be empty".into(),
            });
        }
        Ok(())
    }
}

// ============================================================================
// 4. Customer 360 & RFM Intelligence
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RfmSegment {
    Vip,
    Loyal,
    PotentialLoyal,
    AtRisk,
    Churned,
    NewCustomer,
    Hibernating,
}

impl RfmSegment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Vip => "VIP",
            Self::Loyal => "LOYAL",
            Self::PotentialLoyal => "POTENTIAL_LOYAL",
            Self::AtRisk => "AT_RISK",
            Self::Churned => "CHURNED",
            Self::NewCustomer => "NEW_CUSTOMER",
            Self::Hibernating => "HIBERNATING",
        }
    }

    /// Classify a customer's RFM tier based on real transactional behavior:
    /// - `recency_days`: Days since last successful order.
    /// - `frequency`: Total number of completed orders.
    /// - `monetary`: Total cumulative spend.
    pub fn classify(recency_days: u32, frequency: u32, monetary: Decimal) -> Self {
        if frequency == 0 {
            return Self::NewCustomer;
        }
        let is_high_spender = monetary >= Decimal::new(1000, 0); // e.g. $1000+
        let is_recent = recency_days <= 30;
        let is_moderately_recent = recency_days <= 90;

        if is_recent && frequency >= 5 && is_high_spender {
            Self::Vip
        } else if is_recent && frequency >= 3 {
            Self::Loyal
        } else if is_recent && frequency < 3 {
            Self::NewCustomer
        } else if is_moderately_recent && frequency >= 3 {
            Self::PotentialLoyal
        } else if recency_days > 90 && recency_days <= 180 && frequency >= 2 {
            Self::AtRisk
        } else if recency_days > 180 {
            Self::Churned
        } else {
            Self::Hibernating
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_review_validation() {
        let mut r = ProductReviewDomain {
            id: Uuid::new_v4(),
            product_id: 12,
            user_id: Some(42),
            user_email: "test@example.com".into(),
            user_name: "Test User".into(),
            rating: 5,
            title: Some("Great item".into()),
            content: "Solid quality and fast shipping.".into(),
            pros: vec!["Quality".into()],
            cons: vec![],
            is_verified_buyer: true,
            status: ReviewStatus::Pending,
            admin_reply: None,
            admin_reply_at: None,
            likes_count: 0,
            dislikes_count: 0,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        assert!(r.validate().is_ok());

        r.rating = 6;
        assert!(r.validate().is_err());

        r.rating = 0;
        assert!(r.validate().is_err());

        r.rating = 4;
        r.content = "".into();
        assert!(r.validate().is_err());
    }

    #[test]
    fn test_wallet_overdraft_guard() {
        let mut w = WalletDomain {
            id: Uuid::new_v4(),
            user_id: 42,
            balance: Decimal::new(100, 0), // $100
            currency: "USD".into(),
            is_frozen: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        // Purchase $40 -> Balance $60
        assert!(w.apply_transaction(WalletTransactionType::Purchase, Decimal::new(40, 0)).is_ok());
        assert_eq!(w.balance, Decimal::new(60, 0));

        // Overdraft purchase $70 -> Fails, balance stays $60
        assert!(w.apply_transaction(WalletTransactionType::Purchase, Decimal::new(70, 0)).is_err());
        assert_eq!(w.balance, Decimal::new(60, 0));

        // Refund $50 -> Balance $110
        assert!(w.apply_transaction(WalletTransactionType::OrderRefund, Decimal::new(50, 0)).is_ok());
        assert_eq!(w.balance, Decimal::new(110, 0));
    }

    #[test]
    fn test_rfm_classification() {
        // High frequency + high spend + recent -> VIP
        assert_eq!(
            RfmSegment::classify(10, 6, Decimal::new(1500, 0)),
            RfmSegment::Vip
        );

        // Recent + moderate frequency -> Loyal
        assert_eq!(
            RfmSegment::classify(15, 3, Decimal::new(200, 0)),
            RfmSegment::Loyal
        );

        // Long time no buy (120 days) + past loyal -> At Risk
        assert_eq!(
            RfmSegment::classify(120, 4, Decimal::new(500, 0)),
            RfmSegment::AtRisk
        );

        // Churned (> 180 days)
        assert_eq!(
            RfmSegment::classify(200, 2, Decimal::new(100, 0)),
            RfmSegment::Churned
        );
    }
}
