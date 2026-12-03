//! Enterprise CRM & Customer Experience GraphQL Resolvers.
//!
//! Provides queries and mutations for:
//! 1. Product Reviews & Ratings (Verified Buyer badges, moderation, auto-sync)
//! 2. Customer Digital Wallet & Ledger Transactions
//! 3. Omnichannel Customer Support Helpdesk / Tickets
//! 4. Customer 360 RFM Analytics Intelligence Profile

use async_graphql::*;
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::context::{Bearer, GqlContext};
use saleor_rustify_core::crm::{
    ReviewStatus, TicketDepartment, TicketPriority, TicketStatus,
    WalletTransactionType,
};
use saleor_rustify_db::crm::{
    self, Customer360Profile, ProductReviewRow, SubmitReviewInput, TicketDetails, TicketMessageRow,
    TicketRow, WalletRow, WalletTransactionRow,
};

// ============================================================================
// GraphQL Enums
// ============================================================================

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum ReviewStatusEnum {
    Pending,
    Approved,
    Rejected,
}

impl From<ReviewStatus> for ReviewStatusEnum {
    fn from(s: ReviewStatus) -> Self {
        match s {
            ReviewStatus::Pending => Self::Pending,
            ReviewStatus::Approved => Self::Approved,
            ReviewStatus::Rejected => Self::Rejected,
        }
    }
}

impl From<ReviewStatusEnum> for ReviewStatus {
    fn from(e: ReviewStatusEnum) -> Self {
        match e {
            ReviewStatusEnum::Pending => Self::Pending,
            ReviewStatusEnum::Approved => Self::Approved,
            ReviewStatusEnum::Rejected => Self::Rejected,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum TicketStatusEnum {
    Open,
    InProgress,
    WaitingForCustomer,
    Resolved,
    Closed,
}

impl From<TicketStatus> for TicketStatusEnum {
    fn from(s: TicketStatus) -> Self {
        match s {
            TicketStatus::Open => Self::Open,
            TicketStatus::InProgress => Self::InProgress,
            TicketStatus::WaitingForCustomer => Self::WaitingForCustomer,
            TicketStatus::Resolved => Self::Resolved,
            TicketStatus::Closed => Self::Closed,
        }
    }
}

impl From<TicketStatusEnum> for TicketStatus {
    fn from(e: TicketStatusEnum) -> Self {
        match e {
            TicketStatusEnum::Open => Self::Open,
            TicketStatusEnum::InProgress => Self::InProgress,
            TicketStatusEnum::WaitingForCustomer => Self::WaitingForCustomer,
            TicketStatusEnum::Resolved => Self::Resolved,
            TicketStatusEnum::Closed => Self::Closed,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum TicketPriorityEnum {
    Low,
    Medium,
    High,
    Urgent,
}

impl From<TicketPriority> for TicketPriorityEnum {
    fn from(p: TicketPriority) -> Self {
        match p {
            TicketPriority::Low => Self::Low,
            TicketPriority::Medium => Self::Medium,
            TicketPriority::High => Self::High,
            TicketPriority::Urgent => Self::Urgent,
        }
    }
}

impl From<TicketPriorityEnum> for TicketPriority {
    fn from(e: TicketPriorityEnum) -> Self {
        match e {
            TicketPriorityEnum::Low => Self::Low,
            TicketPriorityEnum::Medium => Self::Medium,
            TicketPriorityEnum::High => Self::High,
            TicketPriorityEnum::Urgent => Self::Urgent,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum TicketDepartmentEnum {
    Support,
    Billing,
    Technical,
    Returns,
}

impl From<TicketDepartment> for TicketDepartmentEnum {
    fn from(d: TicketDepartment) -> Self {
        match d {
            TicketDepartment::Support => Self::Support,
            TicketDepartment::Billing => Self::Billing,
            TicketDepartment::Technical => Self::Technical,
            TicketDepartment::Returns => Self::Returns,
        }
    }
}

impl From<TicketDepartmentEnum> for TicketDepartment {
    fn from(e: TicketDepartmentEnum) -> Self {
        match e {
            TicketDepartmentEnum::Support => Self::Support,
            TicketDepartmentEnum::Billing => Self::Billing,
            TicketDepartmentEnum::Technical => Self::Technical,
            TicketDepartmentEnum::Returns => Self::Returns,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
pub enum WalletTxTypeEnum {
    Deposit,
    OrderRefund,
    Cashback,
    Purchase,
    Withdrawal,
    Adjustment,
}

impl From<WalletTransactionType> for WalletTxTypeEnum {
    fn from(t: WalletTransactionType) -> Self {
        match t {
            WalletTransactionType::Deposit => Self::Deposit,
            WalletTransactionType::OrderRefund => Self::OrderRefund,
            WalletTransactionType::Cashback => Self::Cashback,
            WalletTransactionType::Purchase => Self::Purchase,
            WalletTransactionType::Withdrawal => Self::Withdrawal,
            WalletTransactionType::Adjustment => Self::Adjustment,
        }
    }
}

impl From<WalletTxTypeEnum> for WalletTransactionType {
    fn from(e: WalletTxTypeEnum) -> Self {
        match e {
            WalletTxTypeEnum::Deposit => Self::Deposit,
            WalletTxTypeEnum::OrderRefund => Self::OrderRefund,
            WalletTxTypeEnum::Cashback => Self::Cashback,
            WalletTxTypeEnum::Purchase => Self::Purchase,
            WalletTxTypeEnum::Withdrawal => Self::Withdrawal,
            WalletTxTypeEnum::Adjustment => Self::Adjustment,
        }
    }
}

// ============================================================================
// GraphQL Output Types
// ============================================================================

#[derive(SimpleObject, Clone)]
pub struct ProductReview {
    pub id: ID,
    pub product_id: ID,
    pub user_id: Option<ID>,
    pub user_email: String,
    pub user_name: String,
    pub rating: i32,
    pub title: Option<String>,
    pub content: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
    pub is_verified_buyer: bool,
    pub status: ReviewStatusEnum,
    pub admin_reply: Option<String>,
    pub admin_reply_at: Option<String>,
    pub likes_count: i32,
    pub dislikes_count: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<ProductReviewRow> for ProductReview {
    fn from(r: ProductReviewRow) -> Self {
        let pros: Vec<String> = serde_json::from_value(r.pros).unwrap_or_default();
        let cons: Vec<String> = serde_json::from_value(r.cons).unwrap_or_default();
        let status = ReviewStatus::from_str(&r.status)
            .map(ReviewStatusEnum::from)
            .unwrap_or(ReviewStatusEnum::Pending);

        Self {
            id: ID(r.id.to_string()),
            product_id: ID(r.product_id.to_string()),
            user_id: r.user_id.map(|u| ID(u.to_string())),
            user_email: r.user_email,
            user_name: r.user_name,
            rating: r.rating as i32,
            title: r.title,
            content: r.content,
            pros,
            cons,
            is_verified_buyer: r.is_verified_buyer,
            status,
            admin_reply: r.admin_reply,
            admin_reply_at: r.admin_reply_at.map(|d| d.to_rfc3339()),
            likes_count: r.likes_count,
            dislikes_count: r.dislikes_count,
            created_at: r.created_at.to_rfc3339(),
            updated_at: r.updated_at.to_rfc3339(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct CustomerWallet {
    pub id: ID,
    pub user_id: ID,
    pub balance: Decimal,
    pub currency: String,
    pub is_frozen: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<WalletRow> for CustomerWallet {
    fn from(w: WalletRow) -> Self {
        Self {
            id: ID(w.id.to_string()),
            user_id: ID(w.user_id.to_string()),
            balance: w.balance,
            currency: w.currency,
            is_frozen: w.is_frozen,
            created_at: w.created_at.to_rfc3339(),
            updated_at: w.updated_at.to_rfc3339(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct WalletTransaction {
    pub id: ID,
    pub wallet_id: ID,
    pub amount: Decimal,
    pub transaction_type: String,
    pub reference_id: Option<String>,
    pub description: String,
    pub created_at: String,
}

impl From<WalletTransactionRow> for WalletTransaction {
    fn from(t: WalletTransactionRow) -> Self {
        Self {
            id: ID(t.id.to_string()),
            wallet_id: ID(t.wallet_id.to_string()),
            amount: t.amount,
            transaction_type: t.transaction_type,
            reference_id: t.reference_id,
            description: t.description,
            created_at: t.created_at.to_rfc3339(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct CustomerTicket {
    pub id: ID,
    pub ticket_number: String,
    pub user_id: ID,
    pub order_id: Option<ID>,
    pub subject: String,
    pub priority: TicketPriorityEnum,
    pub status: TicketStatusEnum,
    pub department: TicketDepartmentEnum,
    pub created_at: String,
    pub updated_at: String,
}

impl From<TicketRow> for CustomerTicket {
    fn from(t: TicketRow) -> Self {
        let priority = match t.priority.to_uppercase().as_str() {
            "LOW" => TicketPriorityEnum::Low,
            "HIGH" => TicketPriorityEnum::High,
            "URGENT" => TicketPriorityEnum::Urgent,
            _ => TicketPriorityEnum::Medium,
        };
        let status = match t.status.to_uppercase().as_str() {
            "IN_PROGRESS" => TicketStatusEnum::InProgress,
            "WAITING_FOR_CUSTOMER" => TicketStatusEnum::WaitingForCustomer,
            "RESOLVED" => TicketStatusEnum::Resolved,
            "CLOSED" => TicketStatusEnum::Closed,
            _ => TicketStatusEnum::Open,
        };
        let department = match t.department.to_uppercase().as_str() {
            "BILLING" => TicketDepartmentEnum::Billing,
            "TECHNICAL" => TicketDepartmentEnum::Technical,
            "RETURNS" => TicketDepartmentEnum::Returns,
            _ => TicketDepartmentEnum::Support,
        };

        Self {
            id: ID(t.id.to_string()),
            ticket_number: t.ticket_number,
            user_id: ID(t.user_id.to_string()),
            order_id: t.order_id.map(|o| ID(o.to_string())),
            subject: t.subject,
            priority,
            status,
            department,
            created_at: t.created_at.to_rfc3339(),
            updated_at: t.updated_at.to_rfc3339(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct TicketMessage {
    pub id: ID,
    pub ticket_id: ID,
    pub sender_user_id: ID,
    pub is_staff: bool,
    pub message: String,
    pub attachments: Vec<String>,
    pub created_at: String,
}

impl From<TicketMessageRow> for TicketMessage {
    fn from(m: TicketMessageRow) -> Self {
        let attachments: Vec<String> = serde_json::from_value(m.attachments).unwrap_or_default();
        Self {
            id: ID(m.id.to_string()),
            ticket_id: ID(m.ticket_id.to_string()),
            sender_user_id: ID(m.sender_user_id.to_string()),
            is_staff: m.is_staff,
            message: m.message,
            attachments,
            created_at: m.created_at.to_rfc3339(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct TicketDetailsResult {
    pub ticket: CustomerTicket,
    pub messages: Vec<TicketMessage>,
}

impl From<TicketDetails> for TicketDetailsResult {
    fn from(d: TicketDetails) -> Self {
        Self {
            ticket: CustomerTicket::from(d.ticket),
            messages: d.messages.into_iter().map(TicketMessage::from).collect(),
        }
    }
}

#[derive(SimpleObject, Clone)]
pub struct Customer360ProfileResult {
    pub user_id: ID,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub total_spent: Decimal,
    pub orders_count: i32,
    pub last_order_date: Option<String>,
    pub recency_days: Option<i32>,
    pub rfm_segment: String,
    pub wallet_balance: Decimal,
    pub open_tickets_count: i32,
    pub total_reviews_count: i32,
}

impl From<Customer360Profile> for Customer360ProfileResult {
    fn from(p: Customer360Profile) -> Self {
        Self {
            user_id: ID(p.user_id.to_string()),
            email: p.email,
            first_name: p.first_name,
            last_name: p.last_name,
            total_spent: p.total_spent,
            orders_count: p.orders_count as i32,
            last_order_date: p.last_order_date.map(|d| d.to_rfc3339()),
            recency_days: p.recency_days.map(|r| r as i32),
            rfm_segment: p.rfm_segment,
            wallet_balance: p.wallet_balance,
            open_tickets_count: p.open_tickets_count as i32,
            total_reviews_count: p.total_reviews_count as i32,
        }
    }
}

// ============================================================================
// GraphQL Inputs
// ============================================================================

#[derive(InputObject)]
pub struct ProductReviewInput {
    pub product_id: ID,
    pub rating: i32,
    pub title: Option<String>,
    pub content: String,
    pub pros: Option<Vec<String>>,
    pub cons: Option<Vec<String>>,
    pub user_email: Option<String>,
    pub user_name: Option<String>,
}

#[derive(InputObject)]
pub struct CreateTicketInput {
    pub subject: String,
    pub priority: Option<TicketPriorityEnum>,
    pub department: Option<TicketDepartmentEnum>,
    pub order_id: Option<ID>,
    pub message: String,
    pub attachments: Option<Vec<String>>,
}

#[derive(InputObject)]
pub struct ReplyTicketInput {
    pub ticket_id: ID,
    pub message: String,
    pub attachments: Option<Vec<String>>,
}

// ============================================================================
// Helper functions for Auth & ID Resolution
// ============================================================================

fn bearer_token(ctx: &Context<'_>) -> Option<String> {
    ctx.data_opt::<Bearer>()
        .map(|b| b.0.clone())
        .or_else(|| ctx.data_opt::<GqlContext>().and_then(|g| g.bearer.clone()))
}

/// Identity of the caller, derived exclusively from a verified JWT. Raw
/// bearer values are never treated as user IDs: `parse_gid` accepts integers
/// and base64 GIDs, so a fallback there would let `Bearer 7` impersonate user
/// 7 on wallet/ticket reads.
fn caller_user_id(ctx: &Context<'_>) -> Option<i32> {
    let token = bearer_token(ctx)?;
    let claims = saleor_rustify_core::auth::decode(&token).ok()?;
    saleor_rustify_db::catalog::parse_gid(&claims.user_id)
}

fn is_staff_caller(ctx: &Context<'_>) -> bool {
    if let Some(t) = bearer_token(ctx) {
        if let Ok(claims) = saleor_rustify_core::auth::decode(&t) {
            return claims.is_staff;
        }
    }
    false
}

/// Resolve which user's CRM data is being addressed. A caller may address
/// themselves freely; addressing another user requires a staff token. This is
/// the authorization gate for wallet, ticket and Customer 360 reads.
fn resolve_crm_user_id(ctx: &Context<'_>, explicit_id: Option<&ID>) -> Result<Option<i32>> {
    let caller_id = caller_user_id(ctx);
    let is_staff = is_staff_caller(ctx);

    match explicit_id {
        Some(id) => {
            let uid = saleor_rustify_db::catalog::parse_gid(&id.0)
                .ok_or_else(|| Error::new("invalid user ID"))?;
            if is_staff || caller_id == Some(uid) {
                Ok(Some(uid))
            } else {
                Err(Error::new("forbidden: cannot access another customer's CRM data"))
            }
        }
        None => Ok(caller_id),
    }
}

// ============================================================================
// Root Query: CrmQuery
// ============================================================================

#[derive(Default)]
pub struct CrmQuery;

#[Object]
impl CrmQuery {
    /// Public query: list approved or filtered reviews for a product
    async fn product_reviews(
        &self,
        ctx: &Context<'_>,
        product_id: ID,
        status: Option<ReviewStatusEnum>,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<ProductReview>> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let pid = saleor_rustify_db::catalog::parse_gid(&product_id.0)
            .ok_or_else(|| Error::new("invalid product ID"))?;

        // Only approved reviews are public. Every other status is a
        // moderation view and requires staff permissions.
        let status_filter = match status {
            Some(s) if s != ReviewStatusEnum::Approved => {
                crate::account::require_any_perm(ctx, &["manage_products", "manage_users"]).await?;
                let core_status: ReviewStatus = s.into();
                Some(core_status.as_str().to_string())
            }
            _ => Some("APPROVED".to_string()),
        };

        let rows = crm::list_product_reviews(
            db,
            pid,
            status_filter.as_deref(),
            limit.unwrap_or(20),
            offset.unwrap_or(0),
        )
        .await
        .map_err(|e| Error::new(e.to_string()))?;

        Ok(rows.into_iter().map(ProductReview::from).collect())
    }

    /// Customer / Staff query: get customer wallet details
    async fn customer_wallet(
        &self,
        ctx: &Context<'_>,
        user_id: Option<ID>,
    ) -> Result<Option<CustomerWallet>> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let uid = match resolve_crm_user_id(ctx, user_id.as_ref())? {
            Some(u) => u,
            None => return Ok(None),
        };

        let wallet = crm::get_or_create_wallet(db, uid, "USD")
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(Some(CustomerWallet::from(wallet)))
    }

    /// Retrieve ledger transaction history for a wallet
    async fn wallet_transactions(
        &self,
        ctx: &Context<'_>,
        wallet_id: ID,
        limit: Option<u64>,
        offset: Option<u64>,
    ) -> Result<Vec<WalletTransaction>> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let wid = Uuid::parse_str(&wallet_id.0)
            .map_err(|_| Error::new("invalid wallet ID"))?;

        let (caller_id, _) = crate::account::requester(ctx, db).await?;
        let wallet = crm::get_wallet_by_id(db, wid)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new("wallet not found"))?;
        if wallet.user_id != caller_id {
            crate::account::require_any_perm(ctx, &["manage_users", "handle_payments"]).await?;
        }

        let rows = crm::list_wallet_transactions(
            db,
            wid,
            limit.unwrap_or(50),
            offset.unwrap_or(0),
        )
        .await
        .map_err(|e| Error::new(e.to_string()))?;

        Ok(rows.into_iter().map(WalletTransaction::from).collect())
    }

    /// Retrieve all support tickets for current customer
    async fn customer_tickets(
        &self,
        ctx: &Context<'_>,
        user_id: Option<ID>,
    ) -> Result<Vec<CustomerTicket>> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let uid = match resolve_crm_user_id(ctx, user_id.as_ref())? {
            Some(u) => u,
            None => return Ok(vec![]),
        };

        let rows = crm::list_user_tickets(db, uid)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(rows.into_iter().map(CustomerTicket::from).collect())
    }

    /// Retrieve full ticket details and conversation thread
    async fn ticket_details(
        &self,
        ctx: &Context<'_>,
        ticket_id: ID,
    ) -> Result<Option<TicketDetailsResult>> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let tid = Uuid::parse_str(&ticket_id.0)
            .map_err(|_| Error::new("invalid ticket ID"))?;

        let (caller_id, _) = crate::account::requester(ctx, db).await?;
        match crm::get_ticket_with_messages(db, tid).await {
            Ok(d) => {
                if d.ticket.user_id != caller_id {
                    crate::account::require_any_perm(ctx, &["manage_users", "manage_orders"]).await?;
                }
                Ok(Some(TicketDetailsResult::from(d)))
            }
            Err(e) => {
                tracing::warn!("ticket not found: {e}");
                Ok(None)
            }
        }
    }

    /// Staff/Admin Query: Customer 360 RFM Analytics Intelligence Profile
    async fn customer_360(
        &self,
        ctx: &Context<'_>,
        user_id: ID,
    ) -> Result<Option<Customer360ProfileResult>> {
        crate::account::require_any_perm(ctx, &["manage_users", "manage_orders"]).await?;
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let uid = saleor_rustify_db::catalog::parse_gid(&user_id.0)
            .ok_or_else(|| Error::new("invalid user ID"))?;

        let profile = crm::get_customer_360(db, uid)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(profile.map(Customer360ProfileResult::from))
    }
}

// ============================================================================
// Root Mutation: CrmMutation
// ============================================================================

#[derive(Default)]
pub struct CrmMutation;

#[Object]
impl CrmMutation {
    /// Submit product review with automatic verified buyer check
    async fn submit_product_review(
        &self,
        ctx: &Context<'_>,
        input: ProductReviewInput,
    ) -> Result<ID> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let pid = saleor_rustify_db::catalog::parse_gid(&input.product_id.0)
            .ok_or_else(|| Error::new("invalid product ID"))?;

        let uid = resolve_crm_user_id(ctx, None)?
            .ok_or_else(|| Error::new("authentication required to submit a review"))?;
        let email = input.user_email.unwrap_or_else(|| "customer@example.com".to_string());
        let name = input.user_name.unwrap_or_else(|| "Customer".to_string());

        let submit_input = SubmitReviewInput {
            product_id: pid,
            user_id: Some(uid),
            user_email: email,
            user_name: name,
            rating: input.rating as i16,
            title: input.title,
            content: input.content,
            pros: input.pros.unwrap_or_default(),
            cons: input.cons.unwrap_or_default(),
        };

        let review_id = crm::submit_review(db, submit_input)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(ID(review_id.to_string()))
    }

    /// Staff mutation: moderate review (approve/reject), reply, auto recalculate rating
    async fn moderate_product_review(
        &self,
        ctx: &Context<'_>,
        review_id: ID,
        status: ReviewStatusEnum,
        admin_reply: Option<String>,
    ) -> Result<bool> {
        crate::account::require_any_perm(ctx, &["manage_products", "manage_users"]).await?;
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let rid = Uuid::parse_str(&review_id.0)
            .map_err(|_| Error::new("invalid review ID"))?;

        crm::moderate_review(db, rid, status.into(), admin_reply)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(true)
    }

    /// Staff mutation: adjust customer digital wallet balance
    async fn adjust_wallet_balance(
        &self,
        ctx: &Context<'_>,
        user_id: ID,
        amount: Decimal,
        transaction_type: WalletTxTypeEnum,
        reference_id: Option<String>,
        description: String,
    ) -> Result<CustomerWallet> {
        crate::account::require_any_perm(ctx, &["handle_payments", "manage_users"]).await?;
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let uid = saleor_rustify_db::catalog::parse_gid(&user_id.0)
            .ok_or_else(|| Error::new("invalid user ID"))?;

        let updated = crm::transact_wallet(
            db,
            uid,
            transaction_type.into(),
            amount,
            reference_id,
            &description,
        )
        .await
        .map_err(|e| Error::new(e.to_string()))?;

        Ok(CustomerWallet::from(updated))
    }

    /// Create new support ticket
    async fn create_support_ticket(
        &self,
        ctx: &Context<'_>,
        input: CreateTicketInput,
    ) -> Result<CustomerTicket> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let uid = resolve_crm_user_id(ctx, None)?
            .ok_or_else(|| Error::new("authentication required to open ticket"))?;

        let order_uuid = input
            .order_id
            .and_then(|oid| Uuid::parse_str(&oid.0).ok());

        let priority = input.priority.map(Into::into).unwrap_or(TicketPriority::Medium);
        let department = input.department.map(Into::into).unwrap_or(TicketDepartment::Support);

        let row = crm::create_ticket(
            db,
            uid,
            order_uuid,
            &input.subject,
            priority,
            department,
            &input.message,
            input.attachments.unwrap_or_default(),
        )
        .await
        .map_err(|e| Error::new(e.to_string()))?;

        Ok(CustomerTicket::from(row))
    }

    /// Reply to support ticket
    async fn reply_support_ticket(
        &self,
        ctx: &Context<'_>,
        input: ReplyTicketInput,
    ) -> Result<TicketMessage> {
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let (caller_id, _) = crate::account::requester(ctx, db).await?;

        let tid = Uuid::parse_str(&input.ticket_id.0)
            .map_err(|_| Error::new("invalid ticket ID"))?;

        let details = crm::get_ticket_with_messages(db, tid)
            .await
            .map_err(|_| Error::new("ticket not found"))?;

        let mut is_staff = is_staff_caller(ctx);
        if !is_staff && details.ticket.user_id != caller_id {
            crate::account::require_any_perm(ctx, &["manage_users", "manage_orders"]).await?;
            is_staff = true;
        }

        let msg_row = crm::reply_ticket(
            db,
            tid,
            caller_id,
            is_staff,
            &input.message,
            input.attachments.unwrap_or_default(),
        )
        .await
        .map_err(|e| Error::new(e.to_string()))?;

        Ok(TicketMessage::from(msg_row))
    }

    /// Update ticket status
    async fn update_ticket_status(
        &self,
        ctx: &Context<'_>,
        ticket_id: ID,
        status: TicketStatusEnum,
    ) -> Result<bool> {
        crate::account::require_any_perm(ctx, &["manage_users", "manage_orders"]).await?;
        let db = ctx.data::<GqlContext>()?.db().map_err(|e| Error::new(e.to_string()))?;
        let tid = Uuid::parse_str(&ticket_id.0)
            .map_err(|_| Error::new("invalid ticket ID"))?;

        crm::update_ticket_status(db, tid, status.into())
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(true)
    }
}
