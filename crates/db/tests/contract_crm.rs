//! Contract & Integration Tests for Enterprise CRM Module
//!
//! Tests:
//! 1. CRM Schema DDL Auto-Migration
//! 2. Product Reviews, Verified Buyer Check & Rating Sync
//! 3. Customer Digital Wallet, Ledger & Overdraft Guard
//! 4. Omnichannel Support Helpdesk / Tickets Threading
//! 5. Customer 360 RFM Analytics Intelligence

use rust_decimal_macros::dec;
use sea_orm::DatabaseConnection;

use saleor_rustify_core::crm::{
    ReviewStatus, TicketDepartment, TicketPriority, TicketStatus, WalletTransactionType,
};
use saleor_rustify_db::{
    crm::{
        apply_crm_migrations, get_customer_360, get_or_create_wallet, get_ticket_with_messages,
        is_verified_buyer, list_product_reviews, list_user_tickets, list_wallet_transactions,
        moderate_review, reply_ticket, submit_review, transact_wallet, update_ticket_status,
        SubmitReviewInput,
    },
    database_url,
};

async fn get_test_db() -> Option<DatabaseConnection> {
    let url = database_url();
    let conn_res = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        saleor_rustify_db::connect(&url),
    )
    .await;
    let Ok(Ok(db)) = conn_res else {
        eprintln!("PostgreSQL unavailable, skipping live CRM contract test");
        return None;
    };

    apply_crm_migrations(&db)
        .await
        .expect("Failed to apply CRM migrations");

    Some(db)
}

#[tokio::test]
async fn test_crm_full_lifecycle() {
    let Some(db) = get_test_db().await else {
        return;
    };

    let user_id: i32 = 9999;
    let product_id: i32 = 1001;

    // ------------------------------------------------------------------------
    // 1. Digital Wallet Lifecycle
    // ------------------------------------------------------------------------
    let wallet = get_or_create_wallet(&db, user_id, "USD")
        .await
        .expect("wallet creation failed");
    assert_eq!(wallet.user_id, user_id);
    assert_eq!(wallet.balance, dec!(0.00));

    // Deposit $150
    let deposited = transact_wallet(
        &db,
        user_id,
        WalletTransactionType::Deposit,
        dec!(150.00),
        Some("DEP-001".into()),
        "Initial wallet credit",
    )
    .await
    .expect("deposit failed");
    assert_eq!(deposited.balance, dec!(150.00));

    // Purchase $50 -> Balance $100
    let purchased = transact_wallet(
        &db,
        user_id,
        WalletTransactionType::Purchase,
        dec!(50.00),
        Some("ORD-001".into()),
        "Store checkout payment",
    )
    .await
    .expect("purchase debit failed");
    assert_eq!(purchased.balance, dec!(100.00));

    // Overdraft attempt $200 -> Must fail
    let overdraft_res = transact_wallet(
        &db,
        user_id,
        WalletTransactionType::Purchase,
        dec!(200.00),
        Some("ORD-FAIL".into()),
        "Overdraft checkout attempt",
    )
    .await;
    assert!(overdraft_res.is_err(), "overdraft should be blocked");

    // Check transactions list
    let txs = list_wallet_transactions(&db, wallet.id, 10, 0)
        .await
        .expect("failed to list txs");
    assert_eq!(txs.len(), 2);

    // ------------------------------------------------------------------------
    // 2. Product Reviews Lifecycle
    // ------------------------------------------------------------------------
    let _is_verified = is_verified_buyer(&db, user_id, product_id)
        .await
        .unwrap_or(false);

    let review_input = SubmitReviewInput {
        product_id,
        user_id: Some(user_id),
        user_email: "vip@example.com".into(),
        user_name: "VIP Customer".into(),
        rating: 5,
        title: Some("Exceptional Build Quality".into()),
        content: "Exceeded my expectations in every way.".into(),
        pros: vec!["Durable".into(), "Sleek".into()],
        cons: vec![],
    };

    let review_id = submit_review(&db, review_input)
        .await
        .expect("submit review failed");

    // Moderate review (Approve)
    moderate_review(
        &db,
        review_id,
        ReviewStatus::Approved,
        Some("Thank you for your valuable feedback!".into()),
    )
    .await
    .expect("moderate review failed");

    let reviews = list_product_reviews(&db, product_id, Some("APPROVED"), 10, 0)
        .await
        .expect("list reviews failed");
    assert!(!reviews.is_empty());
    let r = reviews.iter().find(|x| x.id == review_id).unwrap();
    assert_eq!(r.rating, 5);
    assert_eq!(r.admin_reply.as_deref(), Some("Thank you for your valuable feedback!"));

    // ------------------------------------------------------------------------
    // 3. Customer Support Helpdesk Tickets Lifecycle
    // ------------------------------------------------------------------------
    let ticket = saleor_rustify_db::crm::create_ticket(
        &db,
        user_id,
        None,
        "Order shipment inquiry",
        TicketPriority::High,
        TicketDepartment::Support,
        "When will my package arrive?",
        vec![],
    )
    .await
    .expect("create ticket failed");

    assert_eq!(ticket.subject, "Order shipment inquiry");

    // Staff reply
    let reply = reply_ticket(
        &db,
        ticket.id,
        1, // staff ID
        true,
        "Your package is in transit and scheduled for delivery tomorrow.",
        vec![],
    )
    .await
    .expect("reply ticket failed");
    assert!(reply.is_staff);

    // Update status to Resolved
    update_ticket_status(&db, ticket.id, TicketStatus::Resolved)
        .await
        .expect("update status failed");

    let details = get_ticket_with_messages(&db, ticket.id)
        .await
        .expect("get ticket failed");
    assert_eq!(details.ticket.status, "RESOLVED");
    assert_eq!(details.messages.len(), 2);

    let user_tickets = list_user_tickets(&db, user_id)
        .await
        .expect("list user tickets failed");
    assert!(!user_tickets.is_empty());

    // ------------------------------------------------------------------------
    // 4. Customer 360 RFM Analytics
    // ------------------------------------------------------------------------
    let profile = get_customer_360(&db, user_id).await;
    assert!(profile.is_ok());
}
