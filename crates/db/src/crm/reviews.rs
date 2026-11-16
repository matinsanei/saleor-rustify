//! Product Reviews, Ratings & Verified-Buyer Verification Service.

use chrono::Utc;
use sea_orm::{
    ConnectionTrait, DatabaseConnection, DbBackend, FromQueryResult, Statement,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use saleor_rustify_core::crm::{ProductReviewDomain, ReviewStatus};
use crate::{DbError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitReviewInput {
    pub product_id: i32,
    pub user_id: Option<i32>,
    pub user_email: String,
    pub user_name: String,
    pub rating: i16,
    pub title: Option<String>,
    pub content: String,
    pub pros: Vec<String>,
    pub cons: Vec<String>,
}

#[derive(Debug, Clone, FromQueryResult, Serialize, Deserialize)]
pub struct ProductReviewRow {
    pub id: Uuid,
    pub product_id: i32,
    pub user_id: Option<i32>,
    pub user_email: String,
    pub user_name: String,
    pub rating: i16,
    pub title: Option<String>,
    pub content: String,
    pub pros: serde_json::Value,
    pub cons: serde_json::Value,
    pub is_verified_buyer: bool,
    pub status: String,
    pub admin_reply: Option<String>,
    pub admin_reply_at: Option<chrono::DateTime<Utc>>,
    pub likes_count: i32,
    pub dislikes_count: i32,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

/// Check if a user has an actual completed order containing the given product_id
pub async fn is_verified_buyer(
    db: &DatabaseConnection,
    user_id: i32,
    product_id: i32,
) -> Result<bool> {
    // Query order_order join order_orderline join product_productvariant
    let sql = r#"
        SELECT EXISTS (
            SELECT 1 FROM order_order o
            JOIN order_orderline ol ON ol.order_id = o.id
            JOIN product_productvariant pv ON pv.id = ol.variant_id
            WHERE o.user_id = $1
              AND pv.product_id = $2
              AND o.status NOT IN ('draft', 'canceled')
        ) AS exists
    "#;
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [user_id.into(), product_id.into()],
    );
    #[derive(FromQueryResult)]
    struct ExistsResult {
        exists: bool,
    }
    let res = ExistsResult::find_by_statement(stmt).one(db).await?;
    Ok(res.map(|r| r.exists).unwrap_or(false))
}

/// Submit a new product review with automatic verified-buyer detection
pub async fn submit_review(
    db: &DatabaseConnection,
    input: SubmitReviewInput,
) -> Result<Uuid> {
    let review_id = Uuid::new_v4();
    let now = Utc::now();
    let verified = if let Some(uid) = input.user_id {
        is_verified_buyer(db, uid, input.product_id).await.unwrap_or(false)
    } else {
        false
    };

    let domain = ProductReviewDomain {
        id: review_id,
        product_id: input.product_id,
        user_id: input.user_id,
        user_email: input.user_email.clone(),
        user_name: input.user_name.clone(),
        rating: input.rating,
        title: input.title.clone(),
        content: input.content.clone(),
        pros: input.pros.clone(),
        cons: input.cons.clone(),
        is_verified_buyer: verified,
        status: ReviewStatus::Pending,
        admin_reply: None,
        admin_reply_at: None,
        likes_count: 0,
        dislikes_count: 0,
        created_at: now,
        updated_at: now,
    };
    domain.validate().map_err(|e| DbError::App(e.to_string()))?;

    let sql = r#"
        INSERT INTO crm_product_reviews (
            id, product_id, user_id, user_email, user_name,
            rating, title, content, pros, cons,
            is_verified_buyer, status, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5,
            $6, $7, $8, $9, $10,
            $11, 'PENDING', $12, $13
        )
    "#;
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [
            review_id.into(),
            input.product_id.into(),
            input.user_id.into(),
            input.user_email.into(),
            input.user_name.into(),
            input.rating.into(),
            input.title.into(),
            input.content.into(),
            json!(input.pros).into(),
            json!(input.cons).into(),
            verified.into(),
            now.into(),
            now.into(),
        ],
    );
    db.execute(stmt).await?;

    Ok(review_id)
}

/// List reviews for a product (e.g. only APPROVED for public, or all for admin)
pub async fn list_product_reviews(
    db: &DatabaseConnection,
    product_id: i32,
    status_filter: Option<&str>,
    limit: u64,
    offset: u64,
) -> Result<Vec<ProductReviewRow>> {
    let sql = match status_filter {
        Some(_) => format!(
            "SELECT * FROM crm_product_reviews WHERE product_id = $1 AND status = $2 ORDER BY created_at DESC LIMIT {} OFFSET {}",
            limit, offset
        ),
        None => format!(
            "SELECT * FROM crm_product_reviews WHERE product_id = $1 ORDER BY created_at DESC LIMIT {} OFFSET {}",
            limit, offset
        ),
    };
    let values: Vec<sea_orm::Value> = match status_filter {
        Some(st) => vec![product_id.into(), st.to_string().into()],
        None => vec![product_id.into()],
    };
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, &sql, values);
    let rows = ProductReviewRow::find_by_statement(stmt).all(db).await?;
    Ok(rows)
}

/// Moderate a review (Approve / Reject) and update product rating aggregate
pub async fn moderate_review(
    db: &DatabaseConnection,
    review_id: Uuid,
    status: ReviewStatus,
    admin_reply: Option<String>,
) -> Result<()> {
    let now = Utc::now();
    let reply_at = if admin_reply.is_some() { Some(now) } else { None };

    let sql = r#"
        UPDATE crm_product_reviews
        SET status = $1, admin_reply = $2, admin_reply_at = $3, updated_at = $4
        WHERE id = $5
        RETURNING product_id
    "#;
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        sql,
        [
            status.as_str().into(),
            admin_reply.into(),
            reply_at.into(),
            now.into(),
            review_id.into(),
        ],
    );
    #[derive(FromQueryResult)]
    struct ProductIdRow {
        product_id: i32,
    }
    let res = ProductIdRow::find_by_statement(stmt).one(db).await?;
    if let Some(r) = res {
        // Recalculate and sync rating to product_product
        recalculate_product_rating(db, r.product_id).await?;
    }
    Ok(())
}

/// Recalculate average rating of approved reviews and sync to product_product.rating
pub async fn recalculate_product_rating(
    db: &DatabaseConnection,
    product_id: i32,
) -> Result<Option<f64>> {
    let sql = r#"
        SELECT AVG(rating)::float8 AS avg_rating
        FROM crm_product_reviews
        WHERE product_id = $1 AND status = 'APPROVED'
    "#;
    let stmt = Statement::from_sql_and_values(DbBackend::Postgres, sql, [product_id.into()]);
    #[derive(FromQueryResult)]
    struct AvgRow {
        avg_rating: Option<f64>,
    }
    let res = AvgRow::find_by_statement(stmt).one(db).await?;
    let avg = res.and_then(|r| r.avg_rating);

    // Update product_product rating column
    let update_sql = "UPDATE product_product SET rating = $1 WHERE id = $2";
    let update_stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        update_sql,
        [avg.into(), product_id.into()],
    );
    db.execute(update_stmt).await?;

    Ok(avg)
}
