//! Customer 360 & RFM Intelligence Analytics Service.

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{
    DatabaseConnection, DbBackend, FromQueryResult, Statement,
};
use serde::{Deserialize, Serialize};

use saleor_rustify_core::crm::RfmSegment;
use crate::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Customer360Profile {
    pub user_id: i32,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub total_spent: Decimal,
    pub orders_count: u32,
    pub last_order_date: Option<chrono::DateTime<Utc>>,
    pub recency_days: Option<u32>,
    pub rfm_segment: String,
    pub wallet_balance: Decimal,
    pub open_tickets_count: u32,
    pub total_reviews_count: u32,
}

/// Generate Customer 360 Intelligence Profile by aggregating order history,
/// wallet balance, helpdesk activity, and RFM segmentation.
pub async fn get_customer_360(
    db: &DatabaseConnection,
    user_id: i32,
) -> Result<Option<Customer360Profile>> {
    // 1. Fetch user base details from account_user
    let u_sql = "SELECT email, first_name, last_name FROM account_user WHERE id = $1";
    let u_stmt = Statement::from_sql_and_values(DbBackend::Postgres, u_sql, [user_id.into()]);
    #[derive(FromQueryResult)]
    struct UserBase {
        email: String,
        first_name: String,
        last_name: String,
    }
    let user = match UserBase::find_by_statement(u_stmt).one(db).await? {
        Some(u) => u,
        None => return Ok(None),
    };

    // 2. Aggregate orders from order_order
    let ord_sql = r#"
        SELECT
            COALESCE(SUM(total_gross_amount), 0.00) AS total_spent,
            COUNT(id)::int4 AS orders_count,
            MAX(created_at) AS last_order_date
        FROM order_order
        WHERE user_id = $1 AND status NOT IN ('draft', 'canceled')
    "#;
    let ord_stmt = Statement::from_sql_and_values(DbBackend::Postgres, ord_sql, [user_id.into()]);
    #[derive(FromQueryResult)]
    struct OrderStats {
        total_spent: Decimal,
        orders_count: i32,
        last_order_date: Option<chrono::DateTime<Utc>>,
    }
    let stats = OrderStats::find_by_statement(ord_stmt).one(db).await?.unwrap_or(OrderStats {
        total_spent: Decimal::ZERO,
        orders_count: 0,
        last_order_date: None,
    });

    let now = Utc::now();
    let recency_days = stats.last_order_date.map(|d| {
        now.signed_duration_since(d).num_days().max(0) as u32
    });

    let rfm = RfmSegment::classify(
        recency_days.unwrap_or(999),
        stats.orders_count.max(0) as u32,
        stats.total_spent,
    );

    // 3. Wallet balance
    let w_sql = "SELECT balance FROM crm_wallets WHERE user_id = $1";
    let w_stmt = Statement::from_sql_and_values(DbBackend::Postgres, w_sql, [user_id.into()]);
    #[derive(FromQueryResult)]
    struct WalletBal {
        balance: Decimal,
    }
    let wallet_balance = WalletBal::find_by_statement(w_stmt)
        .one(db)
        .await?
        .map(|w| w.balance)
        .unwrap_or(Decimal::ZERO);

    // 4. Open tickets count
    let t_sql = "SELECT COUNT(id)::int4 AS cnt FROM crm_tickets WHERE user_id = $1 AND status IN ('OPEN', 'IN_PROGRESS', 'WAITING_FOR_CUSTOMER')";
    let t_stmt = Statement::from_sql_and_values(DbBackend::Postgres, t_sql, [user_id.into()]);
    #[derive(FromQueryResult)]
    struct Cnt {
        cnt: i32,
    }
    let open_tickets = Cnt::find_by_statement(t_stmt).one(db).await?.map(|c| c.cnt as u32).unwrap_or(0);

    // 5. Total reviews count
    let r_sql = "SELECT COUNT(id)::int4 AS cnt FROM crm_product_reviews WHERE user_id = $1";
    let r_stmt = Statement::from_sql_and_values(DbBackend::Postgres, r_sql, [user_id.into()]);
    let total_reviews = Cnt::find_by_statement(r_stmt).one(db).await?.map(|c| c.cnt as u32).unwrap_or(0);

    Ok(Some(Customer360Profile {
        user_id,
        email: user.email,
        first_name: user.first_name,
        last_name: user.last_name,
        total_spent: stats.total_spent,
        orders_count: stats.orders_count.max(0) as u32,
        last_order_date: stats.last_order_date,
        recency_days,
        rfm_segment: rfm.as_str().to_string(),
        wallet_balance,
        open_tickets_count: open_tickets,
        total_reviews_count: total_reviews,
    }))
}
