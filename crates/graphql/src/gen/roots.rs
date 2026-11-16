//! GraphQL Query and Mutation root fallback stubs.

use async_graphql::*;

use super::enums::*;
use super::inputs::*;
use super::objects::*;

#[derive(Default)]
pub struct GenQuery;

#[Object]
impl GenQuery {

    #[graphql(name = "homepageEvents")]
    async fn homepage_events(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<OrderEventCountableConnection> {

        Some(OrderEventCountableConnection { edges: vec![] })

    }

    #[graphql(name = "ordersTotal")]
    async fn orders_total(&self, #[graphql(name = "period")] _arg_period: Option<ReportingPeriod>, #[graphql(name = "channel")] _arg_channel: Option<String>) -> Option<crate::order::GqlTaxedMoney> {

        None

    }

}


#[derive(Default)]
pub struct GenMutation;

#[Object]
impl GenMutation {

    #[graphql(name = "shopAddressUpdate")]
    async fn shop_address_update(&self, #[graphql(name = "input")] _arg_input: Option<AddressInput>) -> Option<ShopAddressUpdate> {

        Some(ShopAddressUpdate { shop: None, errors: vec![] })

    }

    #[graphql(name = "menuItemBulkDelete")]
    async fn menu_item_bulk_delete(&self, #[graphql(name = "ids")] _arg_ids: Vec<ID>) -> Option<MenuItemBulkDelete> {

        Some(MenuItemBulkDelete { errors: vec![] })

    }

}
