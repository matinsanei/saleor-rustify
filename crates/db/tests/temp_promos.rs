use saleor_rustify_db::database_url;

#[tokio::test]
async fn test_promos() {
    let db = saleor_rustify_db::connect(&database_url()).await.unwrap();
    use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
    let ppvcl = saleor_rustify_db::entities::product_productvariantchannellisting::Entity::find()
        .filter(saleor_rustify_db::entities::product_productvariantchannellisting::Column::VariantId.eq(332))
        .filter(saleor_rustify_db::entities::product_productvariantchannellisting::Column::ChannelId.eq(1))
        .one(&db).await.unwrap().unwrap();
    println!("Variant 332 price: {:?}", ppvcl.price_amount);
}
