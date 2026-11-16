//! GraphQL InputObject types.

use async_graphql::*;
use chrono::{DateTime, Utc};

use super::enums::*;
use super::scalars::*;

#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AccountInput")]
pub struct AccountInput {

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "defaultBillingAddress")]
    pub default_billing_address: Option<AddressInput>,

    #[graphql(name = "defaultShippingAddress")]
    pub default_shipping_address: Option<AddressInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AccountRegisterInput")]
pub struct AccountRegisterInput {

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "email")]
    pub email: String,

    #[graphql(name = "password")]
    pub password: String,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AddressFilterInput")]
pub struct AddressFilterInput {

    #[graphql(name = "phoneNumber")]
    pub phone_number: Option<StringFilterInput>,

    #[graphql(name = "country")]
    pub country: Option<CountryCodeEnumFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AddressInput")]
pub struct AddressInput {

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "companyName")]
    pub company_name: Option<String>,

    #[graphql(name = "streetAddress1")]
    pub street_address1: Option<String>,

    #[graphql(name = "streetAddress2")]
    pub street_address2: Option<String>,

    #[graphql(name = "city")]
    pub city: Option<String>,

    #[graphql(name = "cityArea")]
    pub city_area: Option<String>,

    #[graphql(name = "postalCode")]
    pub postal_code: Option<String>,

    #[graphql(name = "country")]
    pub country: Option<CountryCode>,

    #[graphql(name = "countryArea")]
    pub country_area: Option<String>,

    #[graphql(name = "phone")]
    pub phone: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "skipValidation")]
    pub skip_validation: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppExtensionFilterInput")]
pub struct AppExtensionFilterInput {

    #[graphql(name = "mountName")]
    pub mount_name: Option<Vec<String>>,

    #[graphql(name = "targetName")]
    pub target_name: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppFilterInput")]
pub struct AppFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "type")]
    pub r#type: Option<crate::apps::AppTypeEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppInput")]
pub struct AppInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "identifier")]
    pub identifier: Option<String>,

    #[graphql(name = "permissions")]
    pub permissions: Option<Vec<PermissionEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppInstallInput")]
pub struct AppInstallInput {

    #[graphql(name = "appName")]
    pub app_name: String,

    #[graphql(name = "manifestUrl")]
    pub manifest_url: String,

    #[graphql(name = "activateAfterInstallation")]
    pub activate_after_installation: Option<bool>,

    #[graphql(name = "permissions")]
    pub permissions: Option<Vec<PermissionEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppProblemCreateInput")]
pub struct AppProblemCreateInput {

    #[graphql(name = "message")]
    pub message: String,

    #[graphql(name = "key")]
    pub key: String,

    #[graphql(name = "criticalThreshold")]
    pub critical_threshold: Option<i32>,

    #[graphql(name = "aggregationPeriod")]
    pub aggregation_period: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppProblemDismissByAppInput")]
pub struct AppProblemDismissByAppInput {

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "keys")]
    pub keys: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppProblemDismissByStaffWithIdsInput")]
pub struct AppProblemDismissByStaffWithIdsInput {

    #[graphql(name = "ids")]
    pub ids: Vec<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppProblemDismissByStaffWithKeysInput")]
pub struct AppProblemDismissByStaffWithKeysInput {

    #[graphql(name = "keys")]
    pub keys: Vec<String>,

    #[graphql(name = "app")]
    pub app: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppProblemDismissInput")]
pub struct AppProblemDismissInput {

    #[graphql(name = "byApp")]
    pub by_app: Option<AppProblemDismissByAppInput>,

    #[graphql(name = "byStaffWithIds")]
    pub by_staff_with_ids: Option<AppProblemDismissByStaffWithIdsInput>,

    #[graphql(name = "byStaffWithKeys")]
    pub by_staff_with_keys: Option<AppProblemDismissByStaffWithKeysInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppSortingInput")]
pub struct AppSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: AppSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AppTokenInput")]
pub struct AppTokenInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "app")]
    pub app: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AssignedAttributeReferenceInput")]
pub struct AssignedAttributeReferenceInput {

    #[graphql(name = "referencedIds")]
    pub referenced_ids: Option<ContainsFilterInput>,

    #[graphql(name = "pageSlugs")]
    pub page_slugs: Option<ContainsFilterInput>,

    #[graphql(name = "productSlugs")]
    pub product_slugs: Option<ContainsFilterInput>,

    #[graphql(name = "productVariantSkus")]
    pub product_variant_skus: Option<ContainsFilterInput>,

    #[graphql(name = "categorySlugs")]
    pub category_slugs: Option<ContainsFilterInput>,

    #[graphql(name = "collectionSlugs")]
    pub collection_slugs: Option<ContainsFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AssignedAttributeValueInput")]
pub struct AssignedAttributeValueInput {

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "numeric")]
    pub numeric: Option<DecimalFilterInput>,

    #[graphql(name = "date")]
    pub date: Option<DateRangeInput>,

    #[graphql(name = "dateTime")]
    pub date_time: Option<DateTimeRangeInput>,

    #[graphql(name = "boolean")]
    pub boolean: Option<bool>,

    #[graphql(name = "reference")]
    pub reference: Option<AssignedAttributeReferenceInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AssignedAttributeWhereInput")]
pub struct AssignedAttributeWhereInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<AssignedAttributeValueInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeBulkTranslateInput")]
pub struct AttributeBulkTranslateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: LanguageCodeEnum,

    #[graphql(name = "translationFields")]
    pub translation_fields: NameTranslationInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeBulkUpdateInput")]
pub struct AttributeBulkUpdateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "fields")]
    pub fields: AttributeUpdateInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeChoicesSortingInput")]
pub struct AttributeChoicesSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: AttributeChoicesSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeCreateInput")]
pub struct AttributeCreateInput {

    #[graphql(name = "inputType")]
    pub input_type: Option<AttributeInputTypeEnum>,

    #[graphql(name = "entityType")]
    pub entity_type: Option<AttributeEntityTypeEnum>,

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "type")]
    pub r#type: AttributeTypeEnum,

    #[graphql(name = "unit")]
    pub unit: Option<MeasurementUnitsEnum>,

    #[graphql(name = "values")]
    pub values: Option<Vec<AttributeValueCreateInput>>,

    #[graphql(name = "valueRequired")]
    pub value_required: Option<bool>,

    #[graphql(name = "isVariantOnly")]
    pub is_variant_only: Option<bool>,

    #[graphql(name = "visibleInStorefront")]
    pub visible_in_storefront: Option<bool>,

    #[graphql(name = "filterableInStorefront")]
    pub filterable_in_storefront: Option<bool>,

    #[graphql(name = "filterableInDashboard")]
    pub filterable_in_dashboard: Option<bool>,

    #[graphql(name = "storefrontSearchPosition")]
    pub storefront_search_position: Option<i32>,

    #[graphql(name = "availableInGrid")]
    pub available_in_grid: Option<bool>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "referenceTypes")]
    pub reference_types: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeEntityTypeEnumFilterInput")]
pub struct AttributeEntityTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<AttributeEntityTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<AttributeEntityTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeFilterInput")]
pub struct AttributeFilterInput {

    #[graphql(name = "valueRequired")]
    pub value_required: Option<bool>,

    #[graphql(name = "isVariantOnly")]
    pub is_variant_only: Option<bool>,

    #[graphql(name = "visibleInStorefront")]
    pub visible_in_storefront: Option<bool>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "type")]
    pub r#type: Option<AttributeTypeEnum>,

    #[graphql(name = "inCollection")]
    pub in_collection: Option<ID>,

    #[graphql(name = "inCategory")]
    pub in_category: Option<ID>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

    #[graphql(name = "filterableInStorefront")]
    pub filterable_in_storefront: Option<bool>,

    #[graphql(name = "availableInGrid")]
    pub available_in_grid: Option<bool>,

    #[graphql(name = "filterableInDashboard")]
    pub filterable_in_dashboard: Option<bool>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeInput")]
pub struct AttributeInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<AssignedAttributeValueInput>,

    #[graphql(name = "values")]
    pub values: Option<Vec<String>>,

    #[graphql(name = "valuesRange")]
    pub values_range: Option<IntRangeInput>,

    #[graphql(name = "dateTime")]
    pub date_time: Option<DateTimeRangeInput>,

    #[graphql(name = "date")]
    pub date: Option<DateRangeInput>,

    #[graphql(name = "boolean")]
    pub boolean: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeInputTypeEnumFilterInput")]
pub struct AttributeInputTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<AttributeInputTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<AttributeInputTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeSortingInput")]
pub struct AttributeSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: AttributeSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeTypeEnumFilterInput")]
pub struct AttributeTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<AttributeTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<AttributeTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeUpdateInput")]
pub struct AttributeUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "unit")]
    pub unit: Option<MeasurementUnitsEnum>,

    #[graphql(name = "removeValues")]
    pub remove_values: Option<Vec<ID>>,

    #[graphql(name = "addValues")]
    pub add_values: Option<Vec<AttributeValueUpdateInput>>,

    #[graphql(name = "valueRequired")]
    pub value_required: Option<bool>,

    #[graphql(name = "isVariantOnly")]
    pub is_variant_only: Option<bool>,

    #[graphql(name = "visibleInStorefront")]
    pub visible_in_storefront: Option<bool>,

    #[graphql(name = "filterableInStorefront")]
    pub filterable_in_storefront: Option<bool>,

    #[graphql(name = "filterableInDashboard")]
    pub filterable_in_dashboard: Option<bool>,

    #[graphql(name = "storefrontSearchPosition")]
    pub storefront_search_position: Option<i32>,

    #[graphql(name = "availableInGrid")]
    pub available_in_grid: Option<bool>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "referenceTypes")]
    pub reference_types: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueBulkTranslateInput")]
pub struct AttributeValueBulkTranslateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: LanguageCodeEnum,

    #[graphql(name = "translationFields")]
    pub translation_fields: AttributeValueTranslationInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueCreateInput")]
pub struct AttributeValueCreateInput {

    #[graphql(name = "value")]
    pub value: Option<String>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

    #[graphql(name = "fileUrl")]
    pub file_url: Option<String>,

    #[graphql(name = "contentType")]
    pub content_type: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "name")]
    pub name: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueFilterInput")]
pub struct AttributeValueFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueInput")]
pub struct AttributeValueInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "values")]
    pub values: Option<Vec<String>>,

    #[graphql(name = "dropdown")]
    pub dropdown: Option<AttributeValueSelectableTypeInput>,

    #[graphql(name = "swatch")]
    pub swatch: Option<AttributeValueSelectableTypeInput>,

    #[graphql(name = "multiselect")]
    pub multiselect: Option<Vec<AttributeValueSelectableTypeInput>>,

    #[graphql(name = "numeric")]
    pub numeric: Option<String>,

    #[graphql(name = "file")]
    pub file: Option<String>,

    #[graphql(name = "contentType")]
    pub content_type: Option<String>,

    #[graphql(name = "reference")]
    pub reference: Option<ID>,

    #[graphql(name = "references")]
    pub references: Option<Vec<ID>>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

    #[graphql(name = "boolean")]
    pub boolean: Option<bool>,

    #[graphql(name = "date")]
    pub date: Option<DateTime<Utc>>,

    #[graphql(name = "dateTime")]
    pub date_time: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueSelectableTypeInput")]
pub struct AttributeValueSelectableTypeInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueTranslationInput")]
pub struct AttributeValueTranslationInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueUpdateInput")]
pub struct AttributeValueUpdateInput {

    #[graphql(name = "value")]
    pub value: Option<String>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

    #[graphql(name = "fileUrl")]
    pub file_url: Option<String>,

    #[graphql(name = "contentType")]
    pub content_type: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeValueWhereInput")]
pub struct AttributeValueWhereInput {

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<AttributeValueWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<AttributeValueWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "AttributeWhereInput")]
pub struct AttributeWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "withChoices")]
    pub with_choices: Option<bool>,

    #[graphql(name = "inputType")]
    pub input_type: Option<AttributeInputTypeEnumFilterInput>,

    #[graphql(name = "entityType")]
    pub entity_type: Option<AttributeEntityTypeEnumFilterInput>,

    #[graphql(name = "type")]
    pub r#type: Option<AttributeTypeEnumFilterInput>,

    #[graphql(name = "unit")]
    pub unit: Option<MeasurementUnitsEnumFilterInput>,

    #[graphql(name = "inCollection")]
    pub in_collection: Option<ID>,

    #[graphql(name = "inCategory")]
    pub in_category: Option<ID>,

    #[graphql(name = "valueRequired")]
    pub value_required: Option<bool>,

    #[graphql(name = "visibleInStorefront")]
    pub visible_in_storefront: Option<bool>,

    #[graphql(name = "filterableInDashboard")]
    pub filterable_in_dashboard: Option<bool>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<AttributeWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<AttributeWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "BulkAttributeValueInput")]
pub struct BulkAttributeValueInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "values")]
    pub values: Option<Vec<String>>,

    #[graphql(name = "dropdown")]
    pub dropdown: Option<AttributeValueSelectableTypeInput>,

    #[graphql(name = "swatch")]
    pub swatch: Option<AttributeValueSelectableTypeInput>,

    #[graphql(name = "multiselect")]
    pub multiselect: Option<Vec<AttributeValueSelectableTypeInput>>,

    #[graphql(name = "numeric")]
    pub numeric: Option<String>,

    #[graphql(name = "file")]
    pub file: Option<String>,

    #[graphql(name = "contentType")]
    pub content_type: Option<String>,

    #[graphql(name = "reference")]
    pub reference: Option<ID>,

    #[graphql(name = "references")]
    pub references: Option<Vec<ID>>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

    #[graphql(name = "boolean")]
    pub boolean: Option<bool>,

    #[graphql(name = "date")]
    pub date: Option<DateTime<Utc>>,

    #[graphql(name = "dateTime")]
    pub date_time: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CardInput")]
pub struct CardInput {

    #[graphql(name = "code")]
    pub code: String,

    #[graphql(name = "cvc")]
    pub cvc: Option<String>,

    #[graphql(name = "money")]
    pub money: MoneyInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CardPaymentMethodDetailsInput")]
pub struct CardPaymentMethodDetailsInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "brand")]
    pub brand: Option<String>,

    #[graphql(name = "firstDigits")]
    pub first_digits: Option<String>,

    #[graphql(name = "lastDigits")]
    pub last_digits: Option<String>,

    #[graphql(name = "expMonth")]
    pub exp_month: Option<i32>,

    #[graphql(name = "expYear")]
    pub exp_year: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CatalogueInput")]
pub struct CatalogueInput {

    #[graphql(name = "products")]
    pub products: Option<Vec<ID>>,

    #[graphql(name = "categories")]
    pub categories: Option<Vec<ID>>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "variants")]
    pub variants: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CataloguePredicateInput")]
pub struct CataloguePredicateInput {

    #[graphql(name = "variantPredicate")]
    pub variant_predicate: Option<ProductVariantWhereInput>,

    #[graphql(name = "productPredicate")]
    pub product_predicate: Option<ProductWhereInput>,

    #[graphql(name = "categoryPredicate")]
    pub category_predicate: Option<CategoryWhereInput>,

    #[graphql(name = "collectionPredicate")]
    pub collection_predicate: Option<CollectionWhereInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CataloguePredicateInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CataloguePredicateInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CategoryFilterInput")]
pub struct CategoryFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CategoryInput")]
pub struct CategoryInput {

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "backgroundImage")]
    pub background_image: Option<async_graphql::Upload>,

    #[graphql(name = "backgroundImageAlt")]
    pub background_image_alt: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CategorySortingInput")]
pub struct CategorySortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "field")]
    pub field: CategorySortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CategoryWhereInput")]
pub struct CategoryWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CategoryWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CategoryWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ChannelCreateInput")]
pub struct ChannelCreateInput {

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "stockSettings")]
    pub stock_settings: Option<StockSettingsInput>,

    #[graphql(name = "addShippingZones")]
    pub add_shipping_zones: Option<Vec<ID>>,

    #[graphql(name = "addWarehouses")]
    pub add_warehouses: Option<Vec<ID>>,

    #[graphql(name = "orderSettings")]
    pub order_settings: Option<OrderSettingsInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "checkoutSettings")]
    pub checkout_settings: Option<CheckoutSettingsInput>,

    #[graphql(name = "paymentSettings")]
    pub payment_settings: Option<PaymentSettingsInput>,

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "slug")]
    pub slug: String,

    #[graphql(name = "currencyCode")]
    pub currency_code: String,

    #[graphql(name = "defaultCountry")]
    pub default_country: CountryCode,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ChannelDeleteInput")]
pub struct ChannelDeleteInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ChannelListingUpdateInput")]
pub struct ChannelListingUpdateInput {

    #[graphql(name = "channelListing")]
    pub channel_listing: ID,

    #[graphql(name = "price")]
    pub price: Option<GenPositiveDecimal>,

    #[graphql(name = "costPrice")]
    pub cost_price: Option<GenPositiveDecimal>,

    #[graphql(name = "priorPrice")]
    pub prior_price: Option<GenPositiveDecimal>,

    #[graphql(name = "preorderThreshold")]
    pub preorder_threshold: Option<i32>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ChannelUpdateInput")]
pub struct ChannelUpdateInput {

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "stockSettings")]
    pub stock_settings: Option<StockSettingsInput>,

    #[graphql(name = "addShippingZones")]
    pub add_shipping_zones: Option<Vec<ID>>,

    #[graphql(name = "addWarehouses")]
    pub add_warehouses: Option<Vec<ID>>,

    #[graphql(name = "orderSettings")]
    pub order_settings: Option<OrderSettingsInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "checkoutSettings")]
    pub checkout_settings: Option<CheckoutSettingsInput>,

    #[graphql(name = "paymentSettings")]
    pub payment_settings: Option<PaymentSettingsInput>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "defaultCountry")]
    pub default_country: Option<CountryCode>,

    #[graphql(name = "removeShippingZones")]
    pub remove_shipping_zones: Option<Vec<ID>>,

    #[graphql(name = "removeWarehouses")]
    pub remove_warehouses: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutAddressValidationRules")]
pub struct CheckoutAddressValidationRules {

    #[graphql(name = "checkRequiredFields")]
    pub check_required_fields: Option<bool>,

    #[graphql(name = "checkFieldsFormat")]
    pub check_fields_format: Option<bool>,

    #[graphql(name = "enableFieldsNormalization")]
    pub enable_fields_normalization: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutAutoCompleteInput")]
pub struct CheckoutAutoCompleteInput {

    #[graphql(name = "enabled")]
    pub enabled: bool,

    #[graphql(name = "delay")]
    pub delay: Option<i32>,

    #[graphql(name = "cutOffDate")]
    pub cut_off_date: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutCreateInput")]
pub struct CheckoutCreateInput {

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "lines")]
    pub lines: Vec<CheckoutLineInput>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "saveShippingAddress")]
    pub save_shipping_address: Option<bool>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,

    #[graphql(name = "saveBillingAddress")]
    pub save_billing_address: Option<bool>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressInput>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "validationRules")]
    pub validation_rules: Option<CheckoutValidationRules>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutFilterInput")]
pub struct CheckoutFilterInput {

    #[graphql(name = "customer")]
    pub customer: Option<String>,

    #[graphql(name = "created")]
    pub created: Option<DateRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateRangeInput>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<Vec<CheckoutAuthorizeStatusEnum>>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<Vec<CheckoutChargeStatusEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutLineInput")]
pub struct CheckoutLineInput {

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "variantId")]
    pub variant_id: ID,

    #[graphql(name = "price")]
    pub price: Option<GenPositiveDecimal>,

    #[graphql(name = "priceOverrideReason")]
    pub price_override_reason: Option<String>,

    #[graphql(name = "forceNewLine")]
    pub force_new_line: Option<bool>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutLineUpdateInput")]
pub struct CheckoutLineUpdateInput {

    #[graphql(name = "variantId")]
    pub variant_id: Option<ID>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "price")]
    pub price: Option<GenPositiveDecimal>,

    #[graphql(name = "priceOverrideReason")]
    pub price_override_reason: Option<String>,

    #[graphql(name = "lineId")]
    pub line_id: Option<ID>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutSettingsInput")]
pub struct CheckoutSettingsInput {

    #[graphql(name = "useLegacyErrorFlow")]
    pub use_legacy_error_flow: Option<bool>,

    #[graphql(name = "automaticallyCompleteFullyPaidCheckouts")]
    pub automatically_complete_fully_paid_checkouts: Option<bool>,

    #[graphql(name = "automaticCompletion")]
    pub automatic_completion: Option<CheckoutAutoCompleteInput>,

    #[graphql(name = "allowLegacyGiftCardUse")]
    pub allow_legacy_gift_card_use: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutSortingInput")]
pub struct CheckoutSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: CheckoutSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CheckoutValidationRules")]
pub struct CheckoutValidationRules {

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<CheckoutAddressValidationRules>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<CheckoutAddressValidationRules>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionChannelListingUpdateInput")]
pub struct CollectionChannelListingUpdateInput {

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<PublishableChannelListingInput>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionCreateInput")]
pub struct CollectionCreateInput {

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

    #[graphql(name = "backgroundImage")]
    pub background_image: Option<async_graphql::Upload>,

    #[graphql(name = "backgroundImageAlt")]
    pub background_image_alt: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<DateTime<Utc>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "products")]
    pub products: Option<Vec<ID>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionFilterInput")]
pub struct CollectionFilterInput {

    #[graphql(name = "published")]
    pub published: Option<CollectionPublished>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionInput")]
pub struct CollectionInput {

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

    #[graphql(name = "backgroundImage")]
    pub background_image: Option<async_graphql::Upload>,

    #[graphql(name = "backgroundImageAlt")]
    pub background_image_alt: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<DateTime<Utc>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionSortingInput")]
pub struct CollectionSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "field")]
    pub field: CollectionSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CollectionWhereInput")]
pub struct CollectionWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CollectionWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CollectionWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ConfigurationItemInput")]
pub struct ConfigurationItemInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "value")]
    pub value: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ContainsFilterInput")]
pub struct ContainsFilterInput {

    #[graphql(name = "containsAny")]
    pub contains_any: Option<Vec<String>>,

    #[graphql(name = "containsAll")]
    pub contains_all: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CountryCodeEnumFilterInput")]
pub struct CountryCodeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<CountryCode>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<CountryCode>>,

    #[graphql(name = "notOneOf")]
    pub not_one_of: Option<Vec<CountryCode>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CountryFilterInput")]
pub struct CountryFilterInput {

    #[graphql(name = "attachedToShippingZones")]
    pub attached_to_shipping_zones: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CountryRateInput")]
pub struct CountryRateInput {

    #[graphql(name = "countryCode")]
    pub country_code: CountryCode,

    #[graphql(name = "rate")]
    pub rate: f64,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CountryRateUpdateInput")]
pub struct CountryRateUpdateInput {

    #[graphql(name = "countryCode")]
    pub country_code: CountryCode,

    #[graphql(name = "rate")]
    pub rate: Option<f64>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerBulkUpdateInput")]
pub struct CustomerBulkUpdateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "input")]
    pub input: CustomerInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerFilterInput")]
pub struct CustomerFilterInput {

    #[graphql(name = "dateJoined")]
    pub date_joined: Option<DateRangeInput>,

    #[graphql(name = "numberOfOrders")]
    pub number_of_orders: Option<IntRangeInput>,

    #[graphql(name = "placedOrders")]
    pub placed_orders: Option<DateRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerInput")]
pub struct CustomerInput {

    #[graphql(name = "defaultBillingAddress")]
    pub default_billing_address: Option<AddressInput>,

    #[graphql(name = "defaultShippingAddress")]
    pub default_shipping_address: Option<AddressInput>,

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "isConfirmed")]
    pub is_confirmed: Option<bool>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<ID>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerOrderWhereInput")]
pub struct CustomerOrderWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "number")]
    pub number: Option<IntFilterInput>,

    #[graphql(name = "channelId")]
    pub channel_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<StringFilterInput>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<OrderAuthorizeStatusEnumFilterInput>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<OrderChargeStatusEnumFilterInput>,

    #[graphql(name = "status")]
    pub status: Option<OrderStatusEnumFilterInput>,

    #[graphql(name = "checkoutToken")]
    pub checkout_token: Option<UUIDFilterInput>,

    #[graphql(name = "checkoutId")]
    pub checkout_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "isClickAndCollect")]
    pub is_click_and_collect: Option<bool>,

    #[graphql(name = "isGiftCardUsed")]
    pub is_gift_card_used: Option<bool>,

    #[graphql(name = "isGiftCardBought")]
    pub is_gift_card_bought: Option<bool>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<StringFilterInput>,

    #[graphql(name = "hasInvoices")]
    pub has_invoices: Option<bool>,

    #[graphql(name = "invoices")]
    pub invoices: Option<Vec<InvoiceFilterInput>>,

    #[graphql(name = "hasFulfillments")]
    pub has_fulfillments: Option<bool>,

    #[graphql(name = "linesCount")]
    pub lines_count: Option<IntFilterInput>,

    #[graphql(name = "totalGross")]
    pub total_gross: Option<PriceFilterInput>,

    #[graphql(name = "totalNet")]
    pub total_net: Option<PriceFilterInput>,

    #[graphql(name = "productTypeId")]
    pub product_type_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressFilterInput>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CustomerOrderWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CustomerOrderWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerTypeCreateInput")]
pub struct CustomerTypeCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "isDefault")]
    pub is_default: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerTypeSortingInput")]
pub struct CustomerTypeSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: CustomerTypeSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerTypeUpdateInput")]
pub struct CustomerTypeUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "isDefault")]
    pub is_default: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerTypeWhereInput")]
pub struct CustomerTypeWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "isDefault")]
    pub is_default: Option<bool>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CustomerTypeWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CustomerTypeWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "CustomerWhereInput")]
pub struct CustomerWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "email")]
    pub email: Option<StringFilterInput>,

    #[graphql(name = "firstName")]
    pub first_name: Option<StringFilterInput>,

    #[graphql(name = "lastName")]
    pub last_name: Option<StringFilterInput>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "dateJoined")]
    pub date_joined: Option<DateTimeRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "placedOrdersAt")]
    pub placed_orders_at: Option<DateTimeRangeInput>,

    #[graphql(name = "addresses")]
    pub addresses: Option<AddressFilterInput>,

    #[graphql(name = "numberOfOrders")]
    pub number_of_orders: Option<IntFilterInput>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<GlobalIDFilterInput>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AssignedAttributeWhereInput>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<CustomerWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<CustomerWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DateRangeInput")]
pub struct DateRangeInput {

    #[graphql(name = "gte")]
    pub gte: Option<DateTime<Utc>>,

    #[graphql(name = "lte")]
    pub lte: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DateTimeFilterInput")]
pub struct DateTimeFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<DateTime<Utc>>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<DateTime<Utc>>>,

    #[graphql(name = "range")]
    pub range: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DateTimeRangeInput")]
pub struct DateTimeRangeInput {

    #[graphql(name = "gte")]
    pub gte: Option<DateTime<Utc>>,

    #[graphql(name = "lte")]
    pub lte: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DecimalFilterInput")]
pub struct DecimalFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<GenDecimal>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<GenDecimal>>,

    #[graphql(name = "range")]
    pub range: Option<DecimalRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DecimalRangeInput")]
pub struct DecimalRangeInput {

    #[graphql(name = "gte")]
    pub gte: Option<GenDecimal>,

    #[graphql(name = "lte")]
    pub lte: Option<GenDecimal>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DiscountedObjectWhereInput")]
pub struct DiscountedObjectWhereInput {

    #[graphql(name = "baseSubtotalPrice")]
    pub base_subtotal_price: Option<DecimalFilterInput>,

    #[graphql(name = "baseTotalPrice")]
    pub base_total_price: Option<DecimalFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<DiscountedObjectWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<DiscountedObjectWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DraftOrderCreateInput")]
pub struct DraftOrderCreateInput {

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressInput>,

    #[graphql(name = "saveBillingAddress")]
    pub save_billing_address: Option<bool>,

    #[graphql(name = "user")]
    pub user: Option<ID>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

    #[graphql(name = "discount")]
    pub discount: Option<GenPositiveDecimal>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,

    #[graphql(name = "saveShippingAddress")]
    pub save_shipping_address: Option<bool>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ID>,

    #[graphql(name = "voucher")]
    pub voucher: Option<ID>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<String>,

    #[graphql(name = "customerNote")]
    pub customer_note: Option<String>,

    #[graphql(name = "channelId")]
    pub channel_id: Option<ID>,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "lines")]
    pub lines: Option<Vec<OrderLineCreateInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DraftOrderInput")]
pub struct DraftOrderInput {

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressInput>,

    #[graphql(name = "saveBillingAddress")]
    pub save_billing_address: Option<bool>,

    #[graphql(name = "user")]
    pub user: Option<ID>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

    #[graphql(name = "discount")]
    pub discount: Option<GenPositiveDecimal>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,

    #[graphql(name = "saveShippingAddress")]
    pub save_shipping_address: Option<bool>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ID>,

    #[graphql(name = "voucher")]
    pub voucher: Option<ID>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<String>,

    #[graphql(name = "customerNote")]
    pub customer_note: Option<String>,

    #[graphql(name = "channelId")]
    pub channel_id: Option<ID>,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "DraftOrderWhereInput")]
pub struct DraftOrderWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "number")]
    pub number: Option<IntFilterInput>,

    #[graphql(name = "channelId")]
    pub channel_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "user")]
    pub user: Option<GlobalIDFilterInput>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<StringFilterInput>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<OrderAuthorizeStatusEnumFilterInput>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<OrderChargeStatusEnumFilterInput>,

    #[graphql(name = "isClickAndCollect")]
    pub is_click_and_collect: Option<bool>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<StringFilterInput>,

    #[graphql(name = "lines")]
    pub lines: Option<Vec<LinesFilterInput>>,

    #[graphql(name = "linesCount")]
    pub lines_count: Option<IntFilterInput>,

    #[graphql(name = "transactions")]
    pub transactions: Option<Vec<TransactionFilterInput>>,

    #[graphql(name = "totalGross")]
    pub total_gross: Option<PriceFilterInput>,

    #[graphql(name = "totalNet")]
    pub total_net: Option<PriceFilterInput>,

    #[graphql(name = "productTypeId")]
    pub product_type_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "events")]
    pub events: Option<Vec<OrderEventFilterInput>>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressFilterInput>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<DraftOrderWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<DraftOrderWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "EventDeliveryAttemptSortingInput")]
pub struct EventDeliveryAttemptSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: EventDeliveryAttemptSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "EventDeliveryFilterInput")]
pub struct EventDeliveryFilterInput {

    #[graphql(name = "status")]
    pub status: Option<EventDeliveryStatusEnum>,

    #[graphql(name = "eventType")]
    pub event_type: Option<WebhookEventTypeEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "EventDeliverySortingInput")]
pub struct EventDeliverySortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: EventDeliverySortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportFileFilterInput")]
pub struct ExportFileFilterInput {

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "status")]
    pub status: Option<JobStatusEnum>,

    #[graphql(name = "user")]
    pub user: Option<String>,

    #[graphql(name = "app")]
    pub app: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportFileSortingInput")]
pub struct ExportFileSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: ExportFileSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportGiftCardsInput")]
pub struct ExportGiftCardsInput {

    #[graphql(name = "scope")]
    pub scope: ExportScope,

    #[graphql(name = "filter")]
    pub filter: Option<GiftCardFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "fileType")]
    pub file_type: FileTypesEnum,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportInfoInput")]
pub struct ExportInfoInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<ID>>,

    #[graphql(name = "warehouses")]
    pub warehouses: Option<Vec<ID>>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "fields")]
    pub fields: Option<Vec<ProductFieldEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportProductsInput")]
pub struct ExportProductsInput {

    #[graphql(name = "scope")]
    pub scope: ExportScope,

    #[graphql(name = "filter")]
    pub filter: Option<ProductFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "exportInfo")]
    pub export_info: Option<ExportInfoInput>,

    #[graphql(name = "fileType")]
    pub file_type: FileTypesEnum,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExportVoucherCodesInput")]
pub struct ExportVoucherCodesInput {

    #[graphql(name = "voucherId")]
    pub voucher_id: Option<ID>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "fileType")]
    pub file_type: FileTypesEnum,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ExternalNotificationTriggerInput")]
pub struct ExternalNotificationTriggerInput {

    #[graphql(name = "ids")]
    pub ids: Vec<ID>,

    #[graphql(name = "extraPayload")]
    pub extra_payload: Option<GenJSONString>,

    #[graphql(name = "externalEventType")]
    pub external_event_type: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "FulfillmentCancelInput")]
pub struct FulfillmentCancelInput {

    #[graphql(name = "warehouseId")]
    pub warehouse_id: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "FulfillmentFilterInput")]
pub struct FulfillmentFilterInput {

    #[graphql(name = "status")]
    pub status: Option<FulfillmentStatusEnumFilterInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<FulfillmentWarehouseFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "FulfillmentStatusEnumFilterInput")]
pub struct FulfillmentStatusEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<FulfillmentStatus>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<FulfillmentStatus>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "FulfillmentUpdateTrackingInput")]
pub struct FulfillmentUpdateTrackingInput {

    #[graphql(name = "trackingNumber")]
    pub tracking_number: Option<String>,

    #[graphql(name = "notifyCustomer")]
    pub notify_customer: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "FulfillmentWarehouseFilterInput")]
pub struct FulfillmentWarehouseFilterInput {

    #[graphql(name = "id")]
    pub id: Option<GlobalIDFilterInput>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<StringFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardAddNoteInput")]
pub struct GiftCardAddNoteInput {

    #[graphql(name = "message")]
    pub message: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardBulkCreateInput")]
pub struct GiftCardBulkCreateInput {

    #[graphql(name = "count")]
    pub count: i32,

    #[graphql(name = "balance")]
    pub balance: PriceInput,

    #[graphql(name = "tags")]
    pub tags: Option<Vec<String>>,

    #[graphql(name = "expiryDate")]
    pub expiry_date: Option<DateTime<Utc>>,

    #[graphql(name = "isActive")]
    pub is_active: bool,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardCreateInput")]
pub struct GiftCardCreateInput {

    #[graphql(name = "addTags")]
    pub add_tags: Option<Vec<String>>,

    #[graphql(name = "expiryDate")]
    pub expiry_date: Option<DateTime<Utc>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "balance")]
    pub balance: PriceInput,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: bool,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "assignedTo")]
    pub assigned_to: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardEventFilterInput")]
pub struct GiftCardEventFilterInput {

    #[graphql(name = "type")]
    pub r#type: Option<GiftCardEventsEnum>,

    #[graphql(name = "orders")]
    pub orders: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardFilterInput")]
pub struct GiftCardFilterInput {

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "tags")]
    pub tags: Option<Vec<String>>,

    #[graphql(name = "products")]
    pub products: Option<Vec<ID>>,

    #[graphql(name = "usedBy")]
    pub used_by: Option<Vec<ID>>,

    #[graphql(name = "assignedTo")]
    pub assigned_to: Option<Vec<ID>>,

    #[graphql(name = "used")]
    pub used: Option<bool>,

    #[graphql(name = "currency")]
    pub currency: Option<String>,

    #[graphql(name = "currentBalance")]
    pub current_balance: Option<PriceRangeInput>,

    #[graphql(name = "initialBalance")]
    pub initial_balance: Option<PriceRangeInput>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "createdByEmail")]
    pub created_by_email: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardPaymentMethodDetailsInput")]
pub struct GiftCardPaymentMethodDetailsInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "brand")]
    pub brand: Option<String>,

    #[graphql(name = "lastChars")]
    pub last_chars: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardResendInput")]
pub struct GiftCardResendInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "channel")]
    pub channel: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardSettingsUpdateInput")]
pub struct GiftCardSettingsUpdateInput {

    #[graphql(name = "expiryType")]
    pub expiry_type: Option<GiftCardSettingsExpiryTypeEnum>,

    #[graphql(name = "expiryPeriod")]
    pub expiry_period: Option<TimePeriodInputType>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardSortingInput")]
pub struct GiftCardSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: GiftCardSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardTagFilterInput")]
pub struct GiftCardTagFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GiftCardUpdateInput")]
pub struct GiftCardUpdateInput {

    #[graphql(name = "addTags")]
    pub add_tags: Option<Vec<String>>,

    #[graphql(name = "expiryDate")]
    pub expiry_date: Option<DateTime<Utc>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "removeTags")]
    pub remove_tags: Option<Vec<String>>,

    #[graphql(name = "balanceAmount")]
    pub balance_amount: Option<GenPositiveDecimal>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "GlobalIDFilterInput")]
pub struct GlobalIDFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<ID>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "IntFilterInput")]
pub struct IntFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<i32>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<i32>>,

    #[graphql(name = "range")]
    pub range: Option<IntRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "IntRangeInput")]
pub struct IntRangeInput {

    #[graphql(name = "gte")]
    pub gte: Option<i32>,

    #[graphql(name = "lte")]
    pub lte: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "InvoiceCreateInput")]
pub struct InvoiceCreateInput {

    #[graphql(name = "number")]
    pub number: String,

    #[graphql(name = "url")]
    pub url: String,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "InvoiceFilterInput")]
pub struct InvoiceFilterInput {

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "LinesFilterInput")]
pub struct LinesFilterInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MeasurementUnitsEnumFilterInput")]
pub struct MeasurementUnitsEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<MeasurementUnitsEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<MeasurementUnitsEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MediaInput")]
pub struct MediaInput {

    #[graphql(name = "alt")]
    pub alt: Option<String>,

    #[graphql(name = "image")]
    pub image: Option<async_graphql::Upload>,

    #[graphql(name = "mediaUrl")]
    pub media_url: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MediaSortingInput")]
pub struct MediaSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: MediaChoicesSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuCreateInput")]
pub struct MenuCreateInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "items")]
    pub items: Option<Vec<MenuItemInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuFilterInput")]
pub struct MenuFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<Vec<String>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuInput")]
pub struct MenuInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuItemCreateInput")]
pub struct MenuItemCreateInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "category")]
    pub category: Option<ID>,

    #[graphql(name = "collection")]
    pub collection: Option<ID>,

    #[graphql(name = "page")]
    pub page: Option<ID>,

    #[graphql(name = "menu")]
    pub menu: ID,

    #[graphql(name = "parent")]
    pub parent: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuItemFilterInput")]
pub struct MenuItemFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuItemInput")]
pub struct MenuItemInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "category")]
    pub category: Option<ID>,

    #[graphql(name = "collection")]
    pub collection: Option<ID>,

    #[graphql(name = "page")]
    pub page: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuItemMoveInput")]
pub struct MenuItemMoveInput {

    #[graphql(name = "itemId")]
    pub item_id: ID,

    #[graphql(name = "parentId")]
    pub parent_id: Option<ID>,

    #[graphql(name = "sortOrder")]
    pub sort_order: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuItemSortingInput")]
pub struct MenuItemSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: MenuItemsSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MenuSortingInput")]
pub struct MenuSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: MenuSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MetadataFilter")]
pub struct MetadataFilter {

    #[graphql(name = "key")]
    pub key: String,

    #[graphql(name = "value")]
    pub value: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MetadataFilterInput")]
pub struct MetadataFilterInput {

    #[graphql(name = "key")]
    pub key: String,

    #[graphql(name = "value")]
    pub value: Option<MetadataValueFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MetadataValueFilterInput")]
pub struct MetadataValueFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<String>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MoneyInput")]
pub struct MoneyInput {

    #[graphql(name = "currency")]
    pub currency: String,

    #[graphql(name = "amount")]
    pub amount: GenPositiveDecimal,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "MoveProductInput")]
pub struct MoveProductInput {

    #[graphql(name = "productId")]
    pub product_id: ID,

    #[graphql(name = "sortOrder")]
    pub sort_order: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "NameTranslationInput")]
pub struct NameTranslationInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderAddNoteInput")]
pub struct OrderAddNoteInput {

    #[graphql(name = "message")]
    pub message: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderAuthorizeStatusEnumFilterInput")]
pub struct OrderAuthorizeStatusEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<OrderAuthorizeStatusEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<OrderAuthorizeStatusEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateDeliveryMethodInput")]
pub struct OrderBulkCreateDeliveryMethodInput {

    #[graphql(name = "warehouseId")]
    pub warehouse_id: Option<ID>,

    #[graphql(name = "warehouseName")]
    pub warehouse_name: Option<String>,

    #[graphql(name = "shippingMethodId")]
    pub shipping_method_id: Option<ID>,

    #[graphql(name = "shippingMethodName")]
    pub shipping_method_name: Option<String>,

    #[graphql(name = "shippingPrice")]
    pub shipping_price: Option<TaxedMoneyInput>,

    #[graphql(name = "shippingTaxRate")]
    pub shipping_tax_rate: Option<GenPositiveDecimal>,

    #[graphql(name = "shippingTaxClassId")]
    pub shipping_tax_class_id: Option<ID>,

    #[graphql(name = "shippingTaxClassName")]
    pub shipping_tax_class_name: Option<String>,

    #[graphql(name = "shippingTaxClassMetadata")]
    pub shipping_tax_class_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "shippingTaxClassPrivateMetadata")]
    pub shipping_tax_class_private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateFulfillmentInput")]
pub struct OrderBulkCreateFulfillmentInput {

    #[graphql(name = "trackingCode")]
    pub tracking_code: Option<String>,

    #[graphql(name = "lines")]
    pub lines: Option<Vec<OrderBulkCreateFulfillmentLineInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateFulfillmentLineInput")]
pub struct OrderBulkCreateFulfillmentLineInput {

    #[graphql(name = "variantId")]
    pub variant_id: Option<ID>,

    #[graphql(name = "variantSku")]
    pub variant_sku: Option<String>,

    #[graphql(name = "variantExternalReference")]
    pub variant_external_reference: Option<String>,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "warehouse")]
    pub warehouse: ID,

    #[graphql(name = "orderLineIndex")]
    pub order_line_index: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateInput")]
pub struct OrderBulkCreateInput {

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "channel")]
    pub channel: String,

    #[graphql(name = "createdAt")]
    pub created_at: DateTime<Utc>,

    #[graphql(name = "status")]
    pub status: Option<OrderStatus>,

    #[graphql(name = "user")]
    pub user: OrderBulkCreateUserInput,

    #[graphql(name = "billingAddress")]
    pub billing_address: AddressInput,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,

    #[graphql(name = "currency")]
    pub currency: String,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "customerNote")]
    pub customer_note: Option<String>,

    #[graphql(name = "notes")]
    pub notes: Option<Vec<OrderBulkCreateNoteInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: LanguageCodeEnum,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

    #[graphql(name = "lines")]
    pub lines: Vec<OrderBulkCreateOrderLineInput>,

    #[graphql(name = "deliveryMethod")]
    pub delivery_method: Option<OrderBulkCreateDeliveryMethodInput>,

    #[graphql(name = "giftCards")]
    pub gift_cards: Option<Vec<String>>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<String>,

    #[graphql(name = "discounts")]
    pub discounts: Option<Vec<OrderDiscountCommonInput>>,

    #[graphql(name = "fulfillments")]
    pub fulfillments: Option<Vec<OrderBulkCreateFulfillmentInput>>,

    #[graphql(name = "transactions")]
    pub transactions: Option<Vec<TransactionCreateInput>>,

    #[graphql(name = "invoices")]
    pub invoices: Option<Vec<OrderBulkCreateInvoiceInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateInvoiceInput")]
pub struct OrderBulkCreateInvoiceInput {

    #[graphql(name = "createdAt")]
    pub created_at: DateTime<Utc>,

    #[graphql(name = "number")]
    pub number: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateNoteInput")]
pub struct OrderBulkCreateNoteInput {

    #[graphql(name = "message")]
    pub message: String,

    #[graphql(name = "date")]
    pub date: Option<DateTime<Utc>>,

    #[graphql(name = "userId")]
    pub user_id: Option<ID>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<ID>,

    #[graphql(name = "userExternalReference")]
    pub user_external_reference: Option<ID>,

    #[graphql(name = "appId")]
    pub app_id: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateOrderLineInput")]
pub struct OrderBulkCreateOrderLineInput {

    #[graphql(name = "variantId")]
    pub variant_id: Option<ID>,

    #[graphql(name = "variantSku")]
    pub variant_sku: Option<String>,

    #[graphql(name = "variantExternalReference")]
    pub variant_external_reference: Option<String>,

    #[graphql(name = "variantName")]
    pub variant_name: Option<String>,

    #[graphql(name = "productName")]
    pub product_name: Option<String>,

    #[graphql(name = "productSku")]
    pub product_sku: Option<String>,

    #[graphql(name = "translatedVariantName")]
    pub translated_variant_name: Option<String>,

    #[graphql(name = "translatedProductName")]
    pub translated_product_name: Option<String>,

    #[graphql(name = "createdAt")]
    pub created_at: DateTime<Utc>,

    #[graphql(name = "isShippingRequired")]
    pub is_shipping_required: bool,

    #[graphql(name = "isGiftCard")]
    pub is_gift_card: bool,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "totalPrice")]
    pub total_price: TaxedMoneyInput,

    #[graphql(name = "undiscountedTotalPrice")]
    pub undiscounted_total_price: TaxedMoneyInput,

    #[graphql(name = "unitDiscountReason")]
    pub unit_discount_reason: Option<String>,

    #[graphql(name = "unitDiscountType")]
    pub unit_discount_type: Option<DiscountValueTypeEnum>,

    #[graphql(name = "unitDiscountValue")]
    pub unit_discount_value: Option<GenPositiveDecimal>,

    #[graphql(name = "warehouse")]
    pub warehouse: ID,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "taxRate")]
    pub tax_rate: Option<GenPositiveDecimal>,

    #[graphql(name = "taxClassId")]
    pub tax_class_id: Option<ID>,

    #[graphql(name = "taxClassName")]
    pub tax_class_name: Option<String>,

    #[graphql(name = "taxClassMetadata")]
    pub tax_class_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "taxClassPrivateMetadata")]
    pub tax_class_private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderBulkCreateUserInput")]
pub struct OrderBulkCreateUserInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderChargeStatusEnumFilterInput")]
pub struct OrderChargeStatusEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<OrderChargeStatusEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<OrderChargeStatusEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderDiscountCommonInput")]
pub struct OrderDiscountCommonInput {

    #[graphql(name = "valueType")]
    pub value_type: DiscountValueTypeEnum,

    #[graphql(name = "value")]
    pub value: GenPositiveDecimal,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderDraftFilterInput")]
pub struct OrderDraftFilterInput {

    #[graphql(name = "customer")]
    pub customer: Option<String>,

    #[graphql(name = "created")]
    pub created: Option<DateRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderEventFilterInput")]
pub struct OrderEventFilterInput {

    #[graphql(name = "date")]
    pub date: Option<DateTimeRangeInput>,

    #[graphql(name = "type")]
    pub r#type: Option<OrderEventTypeEnumFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderEventTypeEnumFilterInput")]
pub struct OrderEventTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<OrderEventsEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<OrderEventsEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderFilterInput")]
pub struct OrderFilterInput {

    #[graphql(name = "paymentStatus")]
    pub payment_status: Option<Vec<PaymentChargeStatusEnum>>,

    #[graphql(name = "status")]
    pub status: Option<Vec<OrderStatusFilter>>,

    #[graphql(name = "customer")]
    pub customer: Option<String>,

    #[graphql(name = "created")]
    pub created: Option<DateRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<Vec<OrderAuthorizeStatusEnum>>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<Vec<OrderChargeStatusEnum>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "isClickAndCollect")]
    pub is_click_and_collect: Option<bool>,

    #[graphql(name = "isPreorder")]
    pub is_preorder: Option<bool>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "checkoutTokens")]
    pub checkout_tokens: Option<Vec<String>>,

    #[graphql(name = "giftCardUsed")]
    pub gift_card_used: Option<bool>,

    #[graphql(name = "giftCardBought")]
    pub gift_card_bought: Option<bool>,

    #[graphql(name = "numbers")]
    pub numbers: Option<Vec<String>>,

    #[graphql(name = "checkoutIds")]
    pub checkout_ids: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderFulfillInput")]
pub struct OrderFulfillInput {

    #[graphql(name = "lines")]
    pub lines: Vec<OrderFulfillLineInput>,

    #[graphql(name = "notifyCustomer")]
    pub notify_customer: Option<bool>,

    #[graphql(name = "allowStockToBeExceeded")]
    pub allow_stock_to_be_exceeded: Option<bool>,

    #[graphql(name = "trackingNumber")]
    pub tracking_number: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderFulfillLineInput")]
pub struct OrderFulfillLineInput {

    #[graphql(name = "orderLineId")]
    pub order_line_id: Option<ID>,

    #[graphql(name = "stocks")]
    pub stocks: Vec<OrderFulfillStockInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderFulfillStockInput")]
pub struct OrderFulfillStockInput {

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "warehouse")]
    pub warehouse: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderGrantRefundCreateInput")]
pub struct OrderGrantRefundCreateInput {

    #[graphql(name = "amount")]
    pub amount: Option<GenDecimal>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

    #[graphql(name = "lines")]
    pub lines: Option<Vec<OrderGrantRefundCreateLineInput>>,

    #[graphql(name = "grantRefundForShipping")]
    pub grant_refund_for_shipping: Option<bool>,

    #[graphql(name = "transactionId")]
    pub transaction_id: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderGrantRefundCreateLineInput")]
pub struct OrderGrantRefundCreateLineInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderGrantRefundUpdateInput")]
pub struct OrderGrantRefundUpdateInput {

    #[graphql(name = "amount")]
    pub amount: Option<GenDecimal>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

    #[graphql(name = "addLines")]
    pub add_lines: Option<Vec<OrderGrantRefundUpdateLineAddInput>>,

    #[graphql(name = "removeLines")]
    pub remove_lines: Option<Vec<ID>>,

    #[graphql(name = "grantRefundForShipping")]
    pub grant_refund_for_shipping: Option<bool>,

    #[graphql(name = "transactionId")]
    pub transaction_id: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderGrantRefundUpdateLineAddInput")]
pub struct OrderGrantRefundUpdateLineAddInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderLineCreateInput")]
pub struct OrderLineCreateInput {

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "variantId")]
    pub variant_id: ID,

    #[graphql(name = "forceNewLine")]
    pub force_new_line: Option<bool>,

    #[graphql(name = "price")]
    pub price: Option<GenPositiveDecimal>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderLineInput")]
pub struct OrderLineInput {

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderNoteInput")]
pub struct OrderNoteInput {

    #[graphql(name = "message")]
    pub message: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderPredicateInput")]
pub struct OrderPredicateInput {

    #[graphql(name = "discountedObjectPredicate")]
    pub discounted_object_predicate: Option<DiscountedObjectWhereInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<OrderPredicateInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<OrderPredicateInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderRefundFulfillmentLineInput")]
pub struct OrderRefundFulfillmentLineInput {

    #[graphql(name = "fulfillmentLineId")]
    pub fulfillment_line_id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderRefundLineInput")]
pub struct OrderRefundLineInput {

    #[graphql(name = "orderLineId")]
    pub order_line_id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderRefundProductsInput")]
pub struct OrderRefundProductsInput {

    #[graphql(name = "orderLines")]
    pub order_lines: Option<Vec<OrderRefundLineInput>>,

    #[graphql(name = "fulfillmentLines")]
    pub fulfillment_lines: Option<Vec<OrderRefundFulfillmentLineInput>>,

    #[graphql(name = "amountToRefund")]
    pub amount_to_refund: Option<GenPositiveDecimal>,

    #[graphql(name = "includeShippingCosts")]
    pub include_shipping_costs: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderReturnFulfillmentLineInput")]
pub struct OrderReturnFulfillmentLineInput {

    #[graphql(name = "fulfillmentLineId")]
    pub fulfillment_line_id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "replace")]
    pub replace: Option<bool>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderReturnLineInput")]
pub struct OrderReturnLineInput {

    #[graphql(name = "orderLineId")]
    pub order_line_id: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

    #[graphql(name = "replace")]
    pub replace: Option<bool>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderReturnProductsInput")]
pub struct OrderReturnProductsInput {

    #[graphql(name = "orderLines")]
    pub order_lines: Option<Vec<OrderReturnLineInput>>,

    #[graphql(name = "fulfillmentLines")]
    pub fulfillment_lines: Option<Vec<OrderReturnFulfillmentLineInput>>,

    #[graphql(name = "amountToRefund")]
    pub amount_to_refund: Option<GenPositiveDecimal>,

    #[graphql(name = "includeShippingCosts")]
    pub include_shipping_costs: Option<bool>,

    #[graphql(name = "refund")]
    pub refund: Option<bool>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderSettingsInput")]
pub struct OrderSettingsInput {

    #[graphql(name = "automaticallyConfirmAllNewOrders")]
    pub automatically_confirm_all_new_orders: Option<bool>,

    #[graphql(name = "automaticallyFulfillNonShippableGiftCard")]
    pub automatically_fulfill_non_shippable_gift_card: Option<bool>,

    #[graphql(name = "expireOrdersAfter")]
    pub expire_orders_after: Option<i32>,

    #[graphql(name = "deleteExpiredOrdersAfter")]
    pub delete_expired_orders_after: Option<i32>,

    #[graphql(name = "markAsPaidStrategy")]
    pub mark_as_paid_strategy: Option<MarkAsPaidStrategyEnum>,

    #[graphql(name = "allowUnpaidOrders")]
    pub allow_unpaid_orders: Option<bool>,

    #[graphql(name = "includeDraftOrderInVoucherUsage")]
    pub include_draft_order_in_voucher_usage: Option<bool>,

    #[graphql(name = "draftOrderLinePriceFreezePeriod")]
    pub draft_order_line_price_freeze_period: Option<i32>,

    #[graphql(name = "useLegacyLineDiscountPropagation")]
    pub use_legacy_line_discount_propagation: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderSettingsUpdateInput")]
pub struct OrderSettingsUpdateInput {

    #[graphql(name = "automaticallyConfirmAllNewOrders")]
    pub automatically_confirm_all_new_orders: Option<bool>,

    #[graphql(name = "automaticallyFulfillNonShippableGiftCard")]
    pub automatically_fulfill_non_shippable_gift_card: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderSortingInput")]
pub struct OrderSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: OrderSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderStatusEnumFilterInput")]
pub struct OrderStatusEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<OrderStatus>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<OrderStatus>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderUpdateInput")]
pub struct OrderUpdateInput {

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressInput>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderUpdateShippingInput")]
pub struct OrderUpdateShippingInput {

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OrderWhereInput")]
pub struct OrderWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "number")]
    pub number: Option<IntFilterInput>,

    #[graphql(name = "channelId")]
    pub channel_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "user")]
    pub user: Option<GlobalIDFilterInput>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<StringFilterInput>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<OrderAuthorizeStatusEnumFilterInput>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<OrderChargeStatusEnumFilterInput>,

    #[graphql(name = "status")]
    pub status: Option<OrderStatusEnumFilterInput>,

    #[graphql(name = "checkoutToken")]
    pub checkout_token: Option<UUIDFilterInput>,

    #[graphql(name = "checkoutId")]
    pub checkout_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "isClickAndCollect")]
    pub is_click_and_collect: Option<bool>,

    #[graphql(name = "isGiftCardUsed")]
    pub is_gift_card_used: Option<bool>,

    #[graphql(name = "isGiftCardBought")]
    pub is_gift_card_bought: Option<bool>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<StringFilterInput>,

    #[graphql(name = "hasInvoices")]
    pub has_invoices: Option<bool>,

    #[graphql(name = "invoices")]
    pub invoices: Option<Vec<InvoiceFilterInput>>,

    #[graphql(name = "hasFulfillments")]
    pub has_fulfillments: Option<bool>,

    #[graphql(name = "fulfillments")]
    pub fulfillments: Option<Vec<FulfillmentFilterInput>>,

    #[graphql(name = "lines")]
    pub lines: Option<Vec<LinesFilterInput>>,

    #[graphql(name = "linesCount")]
    pub lines_count: Option<IntFilterInput>,

    #[graphql(name = "transactions")]
    pub transactions: Option<Vec<TransactionFilterInput>>,

    #[graphql(name = "totalGross")]
    pub total_gross: Option<PriceFilterInput>,

    #[graphql(name = "totalNet")]
    pub total_net: Option<PriceFilterInput>,

    #[graphql(name = "productTypeId")]
    pub product_type_id: Option<GlobalIDFilterInput>,

    #[graphql(name = "events")]
    pub events: Option<Vec<OrderEventFilterInput>>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<AddressFilterInput>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<AddressFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<OrderWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<OrderWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "OtherPaymentMethodDetailsInput")]
pub struct OtherPaymentMethodDetailsInput {

    #[graphql(name = "name")]
    pub name: String,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageCreateInput")]
pub struct PageCreateInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "content")]
    pub content: Option<GenJSONString>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<String>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "pageType")]
    pub page_type: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageFilterInput")]
pub struct PageFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "pageTypes")]
    pub page_types: Option<Vec<ID>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageInput")]
pub struct PageInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "content")]
    pub content: Option<GenJSONString>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<String>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageSortingInput")]
pub struct PageSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: PageSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageTranslationInput")]
pub struct PageTranslationInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "content")]
    pub content: Option<GenJSONString>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageTypeCreateInput")]
pub struct PageTypeCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "addAttributes")]
    pub add_attributes: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageTypeFilterInput")]
pub struct PageTypeFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageTypeSortingInput")]
pub struct PageTypeSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: PageTypeSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageTypeUpdateInput")]
pub struct PageTypeUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "addAttributes")]
    pub add_attributes: Option<Vec<ID>>,

    #[graphql(name = "removeAttributes")]
    pub remove_attributes: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PageWhereInput")]
pub struct PageWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "pageType")]
    pub page_type: Option<GlobalIDFilterInput>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AssignedAttributeWhereInput>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<PageWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<PageWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentCheckBalanceInput")]
pub struct PaymentCheckBalanceInput {

    #[graphql(name = "gatewayId")]
    pub gateway_id: String,

    #[graphql(name = "method")]
    pub method: String,

    #[graphql(name = "channel")]
    pub channel: String,

    #[graphql(name = "card")]
    pub card: CardInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentFilterInput")]
pub struct PaymentFilterInput {

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "checkouts")]
    pub checkouts: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentGatewayToInitialize")]
pub struct PaymentGatewayToInitialize {

    #[graphql(name = "id")]
    pub id: String,

    #[graphql(name = "data")]
    pub data: Option<serde_json::Value>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentInput")]
pub struct PaymentInput {

    #[graphql(name = "gateway")]
    pub gateway: String,

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "amount")]
    pub amount: Option<GenPositiveDecimal>,

    #[graphql(name = "returnUrl")]
    pub return_url: Option<String>,

    #[graphql(name = "storePaymentMethod")]
    pub store_payment_method: Option<StorePaymentMethodEnum>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentMethodDetailsCardFilterInput")]
pub struct PaymentMethodDetailsCardFilterInput {

    #[graphql(name = "brand")]
    pub brand: Option<StringFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentMethodDetailsFilterInput")]
pub struct PaymentMethodDetailsFilterInput {

    #[graphql(name = "type")]
    pub r#type: Option<PaymentMethodTypeEnumFilterInput>,

    #[graphql(name = "card")]
    pub card: Option<PaymentMethodDetailsCardFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentMethodDetailsInput")]
pub struct PaymentMethodDetailsInput {

    #[graphql(name = "card")]
    pub card: Option<CardPaymentMethodDetailsInput>,

    #[graphql(name = "other")]
    pub other: Option<OtherPaymentMethodDetailsInput>,

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCardPaymentMethodDetailsInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentMethodTypeEnumFilterInput")]
pub struct PaymentMethodTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<PaymentMethodTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<PaymentMethodTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PaymentSettingsInput")]
pub struct PaymentSettingsInput {

    #[graphql(name = "defaultTransactionFlowStrategy")]
    pub default_transaction_flow_strategy: Option<TransactionFlowStrategyEnum>,

    #[graphql(name = "releaseFundsForExpiredCheckouts")]
    pub release_funds_for_expired_checkouts: Option<bool>,

    #[graphql(name = "checkoutTtlBeforeReleasingFunds")]
    pub checkout_ttl_before_releasing_funds: Option<i32>,

    #[graphql(name = "checkoutReleaseFundsCutOffDate")]
    pub checkout_release_funds_cut_off_date: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PermissionGroupCreateInput")]
pub struct PermissionGroupCreateInput {

    #[graphql(name = "addPermissions")]
    pub add_permissions: Option<Vec<PermissionEnum>>,

    #[graphql(name = "addUsers")]
    pub add_users: Option<Vec<ID>>,

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "restrictedAccessToChannels")]
    pub restricted_access_to_channels: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PermissionGroupFilterInput")]
pub struct PermissionGroupFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PermissionGroupSortingInput")]
pub struct PermissionGroupSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: PermissionGroupSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PermissionGroupUpdateInput")]
pub struct PermissionGroupUpdateInput {

    #[graphql(name = "addPermissions")]
    pub add_permissions: Option<Vec<PermissionEnum>>,

    #[graphql(name = "addUsers")]
    pub add_users: Option<Vec<ID>>,

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "removePermissions")]
    pub remove_permissions: Option<Vec<PermissionEnum>>,

    #[graphql(name = "removeUsers")]
    pub remove_users: Option<Vec<ID>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

    #[graphql(name = "restrictedAccessToChannels")]
    pub restricted_access_to_channels: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PluginFilterInput")]
pub struct PluginFilterInput {

    #[graphql(name = "statusInChannels")]
    pub status_in_channels: Option<PluginStatusInChannelsInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<PluginConfigurationType>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PluginSortingInput")]
pub struct PluginSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: PluginSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PluginStatusInChannelsInput")]
pub struct PluginStatusInChannelsInput {

    #[graphql(name = "active")]
    pub active: bool,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PluginUpdateInput")]
pub struct PluginUpdateInput {

    #[graphql(name = "active")]
    pub active: Option<bool>,

    #[graphql(name = "configuration")]
    pub configuration: Option<Vec<ConfigurationItemInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PreorderSettingsInput")]
pub struct PreorderSettingsInput {

    #[graphql(name = "globalThreshold")]
    pub global_threshold: Option<i32>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PriceFilterInput")]
pub struct PriceFilterInput {

    #[graphql(name = "currency")]
    pub currency: Option<String>,

    #[graphql(name = "amount")]
    pub amount: DecimalFilterInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PriceInput")]
pub struct PriceInput {

    #[graphql(name = "currency")]
    pub currency: String,

    #[graphql(name = "amount")]
    pub amount: GenPositiveDecimal,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PriceRangeInput")]
pub struct PriceRangeInput {

    #[graphql(name = "gte")]
    pub gte: Option<f64>,

    #[graphql(name = "lte")]
    pub lte: Option<f64>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductAttributeAssignInput")]
pub struct ProductAttributeAssignInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "type")]
    pub r#type: ProductAttributeType,

    #[graphql(name = "variantSelection")]
    pub variant_selection: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductAttributeAssignmentUpdateInput")]
pub struct ProductAttributeAssignmentUpdateInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "variantSelection")]
    pub variant_selection: bool,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductBulkCreateInput")]
pub struct ProductBulkCreateInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "category")]
    pub category: Option<ID>,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<ID>,

    #[graphql(name = "taxCode")]
    pub tax_code: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "rating")]
    pub rating: Option<f64>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "productType")]
    pub product_type: ID,

    #[graphql(name = "media")]
    pub media: Option<Vec<MediaInput>>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Option<Vec<ProductChannelListingCreateInput>>,

    #[graphql(name = "variants")]
    pub variants: Option<Vec<ProductVariantBulkCreateInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductBulkTranslateInput")]
pub struct ProductBulkTranslateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: LanguageCodeEnum,

    #[graphql(name = "translationFields")]
    pub translation_fields: TranslationInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductChannelListingAddInput")]
pub struct ProductChannelListingAddInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<DateTime<Utc>>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "visibleInListings")]
    pub visible_in_listings: Option<bool>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

    #[graphql(name = "availableForPurchaseDate")]
    pub available_for_purchase_date: Option<DateTime<Utc>>,

    #[graphql(name = "availableForPurchaseAt")]
    pub available_for_purchase_at: Option<DateTime<Utc>>,

    #[graphql(name = "addVariants")]
    pub add_variants: Option<Vec<ID>>,

    #[graphql(name = "removeVariants")]
    pub remove_variants: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductChannelListingCreateInput")]
pub struct ProductChannelListingCreateInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "visibleInListings")]
    pub visible_in_listings: Option<bool>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

    #[graphql(name = "availableForPurchaseAt")]
    pub available_for_purchase_at: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductChannelListingUpdateInput")]
pub struct ProductChannelListingUpdateInput {

    #[graphql(name = "updateChannels")]
    pub update_channels: Option<Vec<ProductChannelListingAddInput>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductCreateInput")]
pub struct ProductCreateInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "category")]
    pub category: Option<ID>,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<ID>,

    #[graphql(name = "taxCode")]
    pub tax_code: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "rating")]
    pub rating: Option<f64>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "productType")]
    pub product_type: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductFilterInput")]
pub struct ProductFilterInput {

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "categories")]
    pub categories: Option<Vec<ID>>,

    #[graphql(name = "hasCategory")]
    pub has_category: Option<bool>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeInput>>,

    #[graphql(name = "stockAvailability")]
    pub stock_availability: Option<StockAvailability>,

    #[graphql(name = "stocks")]
    pub stocks: Option<ProductStockFilterInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "publishedFrom")]
    pub published_from: Option<DateTime<Utc>>,

    #[graphql(name = "isAvailable")]
    pub is_available: Option<bool>,

    #[graphql(name = "availableFrom")]
    pub available_from: Option<DateTime<Utc>>,

    #[graphql(name = "isVisibleInListing")]
    pub is_visible_in_listing: Option<bool>,

    #[graphql(name = "price")]
    pub price: Option<PriceRangeInput>,

    #[graphql(name = "minimalPrice")]
    pub minimal_price: Option<PriceRangeInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "productTypes")]
    pub product_types: Option<Vec<ID>>,

    #[graphql(name = "giftCard")]
    pub gift_card: Option<bool>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "hasPreorderedVariants")]
    pub has_preordered_variants: Option<bool>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductInput")]
pub struct ProductInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "category")]
    pub category: Option<ID>,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<ID>,

    #[graphql(name = "taxCode")]
    pub tax_code: Option<String>,

    #[graphql(name = "seo")]
    pub seo: Option<SeoInput>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "rating")]
    pub rating: Option<f64>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductMediaCreateInput")]
pub struct ProductMediaCreateInput {

    #[graphql(name = "alt")]
    pub alt: Option<String>,

    #[graphql(name = "image")]
    pub image: Option<async_graphql::Upload>,

    #[graphql(name = "product")]
    pub product: ID,

    #[graphql(name = "mediaUrl")]
    pub media_url: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductMediaTranslationInput")]
pub struct ProductMediaTranslationInput {

    #[graphql(name = "alt")]
    pub alt: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductMediaUpdateInput")]
pub struct ProductMediaUpdateInput {

    #[graphql(name = "alt")]
    pub alt: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductOrder")]
pub struct ProductOrder {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "attributeId")]
    pub attribute_id: Option<ID>,

    #[graphql(name = "field")]
    pub field: Option<ProductOrderField>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductStockFilterInput")]
pub struct ProductStockFilterInput {

    #[graphql(name = "warehouseIds")]
    pub warehouse_ids: Option<Vec<ID>>,

    #[graphql(name = "quantity")]
    pub quantity: Option<IntRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductTypeFilterInput")]
pub struct ProductTypeFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "configurable")]
    pub configurable: Option<ProductTypeConfigurable>,

    #[graphql(name = "productType")]
    pub product_type: Option<ProductTypeEnum>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "kind")]
    pub kind: Option<ProductTypeKindEnum>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductTypeInput")]
pub struct ProductTypeInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "kind")]
    pub kind: Option<ProductTypeKindEnum>,

    #[graphql(name = "hasVariants")]
    pub has_variants: Option<bool>,

    #[graphql(name = "productAttributes")]
    pub product_attributes: Option<Vec<ID>>,

    #[graphql(name = "variantAttributes")]
    pub variant_attributes: Option<Vec<ID>>,

    #[graphql(name = "isShippingRequired")]
    pub is_shipping_required: Option<bool>,

    #[graphql(name = "isDigital")]
    pub is_digital: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "taxCode")]
    pub tax_code: Option<String>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductTypeSortingInput")]
pub struct ProductTypeSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: ProductTypeSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantBulkCreateInput")]
pub struct ProductVariantBulkCreateInput {

    #[graphql(name = "attributes")]
    pub attributes: Vec<BulkAttributeValueInput>,

    #[graphql(name = "sku")]
    pub sku: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "trackInventory")]
    pub track_inventory: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "preorder")]
    pub preorder: Option<PreorderSettingsInput>,

    #[graphql(name = "quantityLimitPerCustomer")]
    pub quantity_limit_per_customer: Option<i32>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "stocks")]
    pub stocks: Option<Vec<StockInput>>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Option<Vec<ProductVariantChannelListingAddInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantBulkTranslateInput")]
pub struct ProductVariantBulkTranslateInput {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "languageCode")]
    pub language_code: LanguageCodeEnum,

    #[graphql(name = "translationFields")]
    pub translation_fields: NameTranslationInput,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantBulkUpdateInput")]
pub struct ProductVariantBulkUpdateInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<BulkAttributeValueInput>>,

    #[graphql(name = "sku")]
    pub sku: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "trackInventory")]
    pub track_inventory: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "preorder")]
    pub preorder: Option<PreorderSettingsInput>,

    #[graphql(name = "quantityLimitPerCustomer")]
    pub quantity_limit_per_customer: Option<i32>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "stocks")]
    pub stocks: Option<ProductVariantStocksUpdateInput>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Option<ProductVariantChannelListingUpdateInput>,

    #[graphql(name = "id")]
    pub id: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantChannelListingAddInput")]
pub struct ProductVariantChannelListingAddInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "price")]
    pub price: GenPositiveDecimal,

    #[graphql(name = "costPrice")]
    pub cost_price: Option<GenPositiveDecimal>,

    #[graphql(name = "priorPrice")]
    pub prior_price: Option<GenPositiveDecimal>,

    #[graphql(name = "preorderThreshold")]
    pub preorder_threshold: Option<i32>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantChannelListingUpdateInput")]
pub struct ProductVariantChannelListingUpdateInput {

    #[graphql(name = "create")]
    pub create: Option<Vec<ProductVariantChannelListingAddInput>>,

    #[graphql(name = "update")]
    pub update: Option<Vec<ChannelListingUpdateInput>>,

    #[graphql(name = "remove")]
    pub remove: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantCreateInput")]
pub struct ProductVariantCreateInput {

    #[graphql(name = "attributes")]
    pub attributes: Vec<AttributeValueInput>,

    #[graphql(name = "sku")]
    pub sku: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "trackInventory")]
    pub track_inventory: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "preorder")]
    pub preorder: Option<PreorderSettingsInput>,

    #[graphql(name = "quantityLimitPerCustomer")]
    pub quantity_limit_per_customer: Option<i32>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "product")]
    pub product: ID,

    #[graphql(name = "stocks")]
    pub stocks: Option<Vec<StockInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantFilterInput")]
pub struct ProductVariantFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "sku")]
    pub sku: Option<Vec<String>>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "isPreorder")]
    pub is_preorder: Option<bool>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantInput")]
pub struct ProductVariantInput {

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "sku")]
    pub sku: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "trackInventory")]
    pub track_inventory: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<GenWeightScalar>,

    #[graphql(name = "preorder")]
    pub preorder: Option<PreorderSettingsInput>,

    #[graphql(name = "quantityLimitPerCustomer")]
    pub quantity_limit_per_customer: Option<i32>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantSortingInput")]
pub struct ProductVariantSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: ProductVariantSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantStocksUpdateInput")]
pub struct ProductVariantStocksUpdateInput {

    #[graphql(name = "create")]
    pub create: Option<Vec<StockInput>>,

    #[graphql(name = "update")]
    pub update: Option<Vec<StockUpdateInput>>,

    #[graphql(name = "remove")]
    pub remove: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductVariantWhereInput")]
pub struct ProductVariantWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "sku")]
    pub sku: Option<StringFilterInput>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AssignedAttributeWhereInput>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<ProductVariantWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<ProductVariantWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ProductWhereInput")]
pub struct ProductWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "slug")]
    pub slug: Option<StringFilterInput>,

    #[graphql(name = "productType")]
    pub product_type: Option<GlobalIDFilterInput>,

    #[graphql(name = "category")]
    pub category: Option<GlobalIDFilterInput>,

    #[graphql(name = "collection")]
    pub collection: Option<GlobalIDFilterInput>,

    #[graphql(name = "isAvailable")]
    pub is_available: Option<bool>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "isVisibleInListing")]
    pub is_visible_in_listing: Option<bool>,

    #[graphql(name = "publishedFrom")]
    pub published_from: Option<DateTime<Utc>>,

    #[graphql(name = "availableFrom")]
    pub available_from: Option<DateTime<Utc>>,

    #[graphql(name = "hasCategory")]
    pub has_category: Option<bool>,

    #[graphql(name = "price")]
    pub price: Option<DecimalFilterInput>,

    #[graphql(name = "minimalPrice")]
    pub minimal_price: Option<DecimalFilterInput>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeInput>>,

    #[graphql(name = "stockAvailability")]
    pub stock_availability: Option<StockAvailability>,

    #[graphql(name = "stocks")]
    pub stocks: Option<ProductStockFilterInput>,

    #[graphql(name = "giftCard")]
    pub gift_card: Option<bool>,

    #[graphql(name = "hasPreorderedVariants")]
    pub has_preordered_variants: Option<bool>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<ProductWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<ProductWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionCreateInput")]
pub struct PromotionCreateInput {

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "type")]
    pub r#type: PromotionTypeEnum,

    #[graphql(name = "rules")]
    pub rules: Option<Vec<PromotionRuleInput>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionRuleCreateInput")]
pub struct PromotionRuleCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "cataloguePredicate")]
    pub catalogue_predicate: Option<CataloguePredicateInput>,

    #[graphql(name = "orderPredicate")]
    pub order_predicate: Option<OrderPredicateInput>,

    #[graphql(name = "rewardValueType")]
    pub reward_value_type: Option<RewardValueTypeEnum>,

    #[graphql(name = "rewardValue")]
    pub reward_value: Option<GenPositiveDecimal>,

    #[graphql(name = "rewardType")]
    pub reward_type: Option<RewardTypeEnum>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "gifts")]
    pub gifts: Option<Vec<ID>>,

    #[graphql(name = "promotion")]
    pub promotion: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionRuleInput")]
pub struct PromotionRuleInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "cataloguePredicate")]
    pub catalogue_predicate: Option<CataloguePredicateInput>,

    #[graphql(name = "orderPredicate")]
    pub order_predicate: Option<OrderPredicateInput>,

    #[graphql(name = "rewardValueType")]
    pub reward_value_type: Option<RewardValueTypeEnum>,

    #[graphql(name = "rewardValue")]
    pub reward_value: Option<GenPositiveDecimal>,

    #[graphql(name = "rewardType")]
    pub reward_type: Option<RewardTypeEnum>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "gifts")]
    pub gifts: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionRuleTranslationInput")]
pub struct PromotionRuleTranslationInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionRuleUpdateInput")]
pub struct PromotionRuleUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "cataloguePredicate")]
    pub catalogue_predicate: Option<CataloguePredicateInput>,

    #[graphql(name = "orderPredicate")]
    pub order_predicate: Option<OrderPredicateInput>,

    #[graphql(name = "rewardValueType")]
    pub reward_value_type: Option<RewardValueTypeEnum>,

    #[graphql(name = "rewardValue")]
    pub reward_value: Option<GenPositiveDecimal>,

    #[graphql(name = "rewardType")]
    pub reward_type: Option<RewardTypeEnum>,

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ID>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

    #[graphql(name = "addGifts")]
    pub add_gifts: Option<Vec<ID>>,

    #[graphql(name = "removeGifts")]
    pub remove_gifts: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionSortingInput")]
pub struct PromotionSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: PromotionSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionTranslationInput")]
pub struct PromotionTranslationInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionTypeEnumFilterInput")]
pub struct PromotionTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<PromotionTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<PromotionTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionUpdateInput")]
pub struct PromotionUpdateInput {

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PromotionWhereInput")]
pub struct PromotionWhereInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "name")]
    pub name: Option<StringFilterInput>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTimeFilterInput>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTimeFilterInput>,

    #[graphql(name = "isOldSale")]
    pub is_old_sale: Option<bool>,

    #[graphql(name = "type")]
    pub r#type: Option<PromotionTypeEnumFilterInput>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<PromotionWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<PromotionWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "PublishableChannelListingInput")]
pub struct PublishableChannelListingInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "publicationDate")]
    pub publication_date: Option<DateTime<Utc>>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "RefundSettingsUpdateInput")]
pub struct RefundSettingsUpdateInput {

    #[graphql(name = "refundReasonReferenceType")]
    pub refund_reason_reference_type: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ReorderInput")]
pub struct ReorderInput {

    #[graphql(name = "id")]
    pub id: ID,

    #[graphql(name = "sortOrder")]
    pub sort_order: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ReturnSettingsUpdateInput")]
pub struct ReturnSettingsUpdateInput {

    #[graphql(name = "returnReasonReferenceType")]
    pub return_reason_reference_type: ID,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SaleChannelListingAddInput")]
pub struct SaleChannelListingAddInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "discountValue")]
    pub discount_value: GenPositiveDecimal,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SaleChannelListingInput")]
pub struct SaleChannelListingInput {

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<SaleChannelListingAddInput>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SaleFilterInput")]
pub struct SaleFilterInput {

    #[graphql(name = "status")]
    pub status: Option<Vec<DiscountStatusEnum>>,

    #[graphql(name = "saleType")]
    pub sale_type: Option<DiscountValueTypeEnum>,

    #[graphql(name = "started")]
    pub started: Option<DateTimeRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTimeRangeInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SaleInput")]
pub struct SaleInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<DiscountValueTypeEnum>,

    #[graphql(name = "value")]
    pub value: Option<GenPositiveDecimal>,

    #[graphql(name = "products")]
    pub products: Option<Vec<ID>>,

    #[graphql(name = "variants")]
    pub variants: Option<Vec<ID>>,

    #[graphql(name = "categories")]
    pub categories: Option<Vec<ID>>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SaleSortingInput")]
pub struct SaleSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "field")]
    pub field: SaleSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SeoInput")]
pub struct SeoInput {

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingMethodChannelListingAddInput")]
pub struct ShippingMethodChannelListingAddInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "price")]
    pub price: Option<GenPositiveDecimal>,

    #[graphql(name = "minimumOrderPrice")]
    pub minimum_order_price: Option<GenPositiveDecimal>,

    #[graphql(name = "maximumOrderPrice")]
    pub maximum_order_price: Option<GenPositiveDecimal>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingMethodChannelListingInput")]
pub struct ShippingMethodChannelListingInput {

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ShippingMethodChannelListingAddInput>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingPostalCodeRulesCreateInputRange")]
pub struct ShippingPostalCodeRulesCreateInputRange {

    #[graphql(name = "start")]
    pub start: String,

    #[graphql(name = "end")]
    pub end: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingPriceExcludeProductsInput")]
pub struct ShippingPriceExcludeProductsInput {

    #[graphql(name = "products")]
    pub products: Vec<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingPriceInput")]
pub struct ShippingPriceInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "minimumOrderWeight")]
    pub minimum_order_weight: Option<GenWeightScalar>,

    #[graphql(name = "maximumOrderWeight")]
    pub maximum_order_weight: Option<GenWeightScalar>,

    #[graphql(name = "maximumDeliveryDays")]
    pub maximum_delivery_days: Option<i32>,

    #[graphql(name = "minimumDeliveryDays")]
    pub minimum_delivery_days: Option<i32>,

    #[graphql(name = "type")]
    pub r#type: Option<ShippingMethodTypeEnum>,

    #[graphql(name = "shippingZone")]
    pub shipping_zone: Option<ID>,

    #[graphql(name = "addPostalCodeRules")]
    pub add_postal_code_rules: Option<Vec<ShippingPostalCodeRulesCreateInputRange>>,

    #[graphql(name = "deletePostalCodeRules")]
    pub delete_postal_code_rules: Option<Vec<ID>>,

    #[graphql(name = "inclusionType")]
    pub inclusion_type: Option<PostalCodeRuleInclusionTypeEnum>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<ID>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingPriceTranslationInput")]
pub struct ShippingPriceTranslationInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingZoneCreateInput")]
pub struct ShippingZoneCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

    #[graphql(name = "countries")]
    pub countries: Option<Vec<String>>,

    #[graphql(name = "default")]
    pub default: Option<bool>,

    #[graphql(name = "addWarehouses")]
    pub add_warehouses: Option<Vec<ID>>,

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingZoneFilterInput")]
pub struct ShippingZoneFilterInput {

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShippingZoneUpdateInput")]
pub struct ShippingZoneUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

    #[graphql(name = "countries")]
    pub countries: Option<Vec<String>>,

    #[graphql(name = "default")]
    pub default: Option<bool>,

    #[graphql(name = "addWarehouses")]
    pub add_warehouses: Option<Vec<ID>>,

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<ID>>,

    #[graphql(name = "removeWarehouses")]
    pub remove_warehouses: Option<Vec<ID>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShopSettingsInput")]
pub struct ShopSettingsInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "headerText")]
    pub header_text: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

    #[graphql(name = "trackInventoryByDefault")]
    pub track_inventory_by_default: Option<bool>,

    #[graphql(name = "defaultWeightUnit")]
    pub default_weight_unit: Option<WeightUnitsEnum>,

    #[graphql(name = "fulfillmentAutoApprove")]
    pub fulfillment_auto_approve: Option<bool>,

    #[graphql(name = "fulfillmentAllowUnpaid")]
    pub fulfillment_allow_unpaid: Option<bool>,

    #[graphql(name = "defaultMailSenderName")]
    pub default_mail_sender_name: Option<String>,

    #[graphql(name = "defaultMailSenderAddress")]
    pub default_mail_sender_address: Option<String>,

    #[graphql(name = "customerSetPasswordUrl")]
    pub customer_set_password_url: Option<String>,

    #[graphql(name = "reserveStockDurationAnonymousUser")]
    pub reserve_stock_duration_anonymous_user: Option<i32>,

    #[graphql(name = "reserveStockDurationAuthenticatedUser")]
    pub reserve_stock_duration_authenticated_user: Option<i32>,

    #[graphql(name = "limitQuantityPerCheckout")]
    pub limit_quantity_per_checkout: Option<i32>,

    #[graphql(name = "enableAccountConfirmationByEmail")]
    pub enable_account_confirmation_by_email: Option<bool>,

    #[graphql(name = "allowLoginWithoutConfirmation")]
    pub allow_login_without_confirmation: Option<bool>,

    #[graphql(name = "allowStorefrontTraffic")]
    pub allow_storefront_traffic: Option<bool>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "preserveAllAddressFields")]
    pub preserve_all_address_fields: Option<bool>,

    #[graphql(name = "passwordLoginMode")]
    pub password_login_mode: Option<PasswordLoginModeEnum>,

    #[graphql(name = "useLegacyShippingZoneStockAvailability")]
    pub use_legacy_shipping_zone_stock_availability: Option<bool>,

    #[graphql(name = "includeTaxesInPrices")]
    pub include_taxes_in_prices: Option<bool>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "chargeTaxesOnShipping")]
    pub charge_taxes_on_shipping: Option<bool>,

    #[graphql(name = "useLegacyUpdateWebhookEmission")]
    pub use_legacy_update_webhook_emission: Option<bool>,

    #[graphql(name = "accountConfirmMergeMode")]
    pub account_confirm_merge_mode: Option<AccountConfirmModeEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "ShopSettingsTranslationInput")]
pub struct ShopSettingsTranslationInput {

    #[graphql(name = "headerText")]
    pub header_text: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "SiteDomainInput")]
pub struct SiteDomainInput {

    #[graphql(name = "domain")]
    pub domain: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StaffCreateInput")]
pub struct StaffCreateInput {

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "addGroups")]
    pub add_groups: Option<Vec<ID>>,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StaffNotificationRecipientInput")]
pub struct StaffNotificationRecipientInput {

    #[graphql(name = "user")]
    pub user: Option<ID>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "active")]
    pub active: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StaffUpdateInput")]
pub struct StaffUpdateInput {

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "addGroups")]
    pub add_groups: Option<Vec<ID>>,

    #[graphql(name = "removeGroups")]
    pub remove_groups: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StaffUserInput")]
pub struct StaffUserInput {

    #[graphql(name = "status")]
    pub status: Option<StaffMemberStatus>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StockBulkUpdateInput")]
pub struct StockBulkUpdateInput {

    #[graphql(name = "variantId")]
    pub variant_id: Option<ID>,

    #[graphql(name = "variantExternalReference")]
    pub variant_external_reference: Option<String>,

    #[graphql(name = "warehouseId")]
    pub warehouse_id: Option<ID>,

    #[graphql(name = "warehouseExternalReference")]
    pub warehouse_external_reference: Option<String>,

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StockFilterInput")]
pub struct StockFilterInput {

    #[graphql(name = "quantity")]
    pub quantity: Option<f64>,

    #[graphql(name = "search")]
    pub search: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StockInput")]
pub struct StockInput {

    #[graphql(name = "warehouse")]
    pub warehouse: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StockSettingsInput")]
pub struct StockSettingsInput {

    #[graphql(name = "allocationStrategy")]
    pub allocation_strategy: AllocationStrategyEnum,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StockUpdateInput")]
pub struct StockUpdateInput {

    #[graphql(name = "stock")]
    pub stock: ID,

    #[graphql(name = "quantity")]
    pub quantity: i32,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "StringFilterInput")]
pub struct StringFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<String>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxClassCreateInput")]
pub struct TaxClassCreateInput {

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "createCountryRates")]
    pub create_country_rates: Option<Vec<CountryRateInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxClassFilterInput")]
pub struct TaxClassFilterInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "countries")]
    pub countries: Option<Vec<CountryCode>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxClassRateInput")]
pub struct TaxClassRateInput {

    #[graphql(name = "taxClassId")]
    pub tax_class_id: Option<ID>,

    #[graphql(name = "rate")]
    pub rate: Option<f64>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxClassSortingInput")]
pub struct TaxClassSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: TaxClassSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxClassUpdateInput")]
pub struct TaxClassUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "updateCountryRates")]
    pub update_country_rates: Option<Vec<CountryRateUpdateInput>>,

    #[graphql(name = "removeCountryRates")]
    pub remove_country_rates: Option<Vec<CountryCode>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxConfigurationFilterInput")]
pub struct TaxConfigurationFilterInput {

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxConfigurationPerCountryInput")]
pub struct TaxConfigurationPerCountryInput {

    #[graphql(name = "countryCode")]
    pub country_code: CountryCode,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: bool,

    #[graphql(name = "taxCalculationStrategy")]
    pub tax_calculation_strategy: Option<TaxCalculationStrategy>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: bool,

    #[graphql(name = "taxAppId")]
    pub tax_app_id: Option<String>,

    #[graphql(name = "useWeightedTaxForShipping")]
    pub use_weighted_tax_for_shipping: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxConfigurationUpdateInput")]
pub struct TaxConfigurationUpdateInput {

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "taxCalculationStrategy")]
    pub tax_calculation_strategy: Option<TaxCalculationStrategy>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "pricesEnteredWithTax")]
    pub prices_entered_with_tax: Option<bool>,

    #[graphql(name = "updateCountriesConfiguration")]
    pub update_countries_configuration: Option<Vec<TaxConfigurationPerCountryInput>>,

    #[graphql(name = "removeCountriesConfiguration")]
    pub remove_countries_configuration: Option<Vec<CountryCode>>,

    #[graphql(name = "useWeightedTaxForShipping")]
    pub use_weighted_tax_for_shipping: Option<bool>,

    #[graphql(name = "taxAppId")]
    pub tax_app_id: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TaxedMoneyInput")]
pub struct TaxedMoneyInput {

    #[graphql(name = "gross")]
    pub gross: GenPositiveDecimal,

    #[graphql(name = "net")]
    pub net: GenPositiveDecimal,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TimePeriodInputType")]
pub struct TimePeriodInputType {

    #[graphql(name = "amount")]
    pub amount: i32,

    #[graphql(name = "type")]
    pub r#type: TimePeriodTypeEnum,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionCreateInput")]
pub struct TransactionCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<String>,

    #[graphql(name = "availableActions")]
    pub available_actions: Option<Vec<TransactionActionEnum>>,

    #[graphql(name = "amountAuthorized")]
    pub amount_authorized: Option<MoneyInput>,

    #[graphql(name = "amountCharged")]
    pub amount_charged: Option<MoneyInput>,

    #[graphql(name = "amountRefunded")]
    pub amount_refunded: Option<MoneyInput>,

    #[graphql(name = "amountCanceled")]
    pub amount_canceled: Option<MoneyInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalUrl")]
    pub external_url: Option<String>,

    #[graphql(name = "paymentMethodDetails")]
    pub payment_method_details: Option<PaymentMethodDetailsInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionEventFilterInput")]
pub struct TransactionEventFilterInput {

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "type")]
    pub r#type: Option<TransactionEventTypeEnumFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionEventInput")]
pub struct TransactionEventInput {

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionEventTypeEnumFilterInput")]
pub struct TransactionEventTypeEnumFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<TransactionEventTypeEnum>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<TransactionEventTypeEnum>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionFilterInput")]
pub struct TransactionFilterInput {

    #[graphql(name = "paymentMethodDetails")]
    pub payment_method_details: Option<PaymentMethodDetailsFilterInput>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<StringFilterInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<MetadataFilterInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionSortingInput")]
pub struct TransactionSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: TransactionSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionUpdateInput")]
pub struct TransactionUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<String>,

    #[graphql(name = "availableActions")]
    pub available_actions: Option<Vec<TransactionActionEnum>>,

    #[graphql(name = "amountAuthorized")]
    pub amount_authorized: Option<MoneyInput>,

    #[graphql(name = "amountCharged")]
    pub amount_charged: Option<MoneyInput>,

    #[graphql(name = "amountRefunded")]
    pub amount_refunded: Option<MoneyInput>,

    #[graphql(name = "amountCanceled")]
    pub amount_canceled: Option<MoneyInput>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "externalUrl")]
    pub external_url: Option<String>,

    #[graphql(name = "paymentMethodDetails")]
    pub payment_method_details: Option<PaymentMethodDetailsInput>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TransactionWhereInput")]
pub struct TransactionWhereInput {

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<StringFilterInput>,

    #[graphql(name = "appIdentifier")]
    pub app_identifier: Option<StringFilterInput>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTimeRangeInput>,

    #[graphql(name = "modifiedAt")]
    pub modified_at: Option<DateTimeRangeInput>,

    #[graphql(name = "events")]
    pub events: Option<Vec<TransactionEventFilterInput>>,

    #[graphql(name = "AND")]
    pub and: Option<Vec<TransactionWhereInput>>,

    #[graphql(name = "OR")]
    pub or: Option<Vec<TransactionWhereInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "TranslationInput")]
pub struct TranslationInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "UUIDFilterInput")]
pub struct UUIDFilterInput {

    #[graphql(name = "eq")]
    pub eq: Option<String>,

    #[graphql(name = "oneOf")]
    pub one_of: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "UpdateInvoiceInput")]
pub struct UpdateInvoiceInput {

    #[graphql(name = "number")]
    pub number: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "UserCreateInput")]
pub struct UserCreateInput {

    #[graphql(name = "defaultBillingAddress")]
    pub default_billing_address: Option<AddressInput>,

    #[graphql(name = "defaultShippingAddress")]
    pub default_shipping_address: Option<AddressInput>,

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Option<Vec<crate::common::MetadataInput>>,

    #[graphql(name = "languageCode")]
    pub language_code: Option<LanguageCodeEnum>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "isConfirmed")]
    pub is_confirmed: Option<bool>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<ID>,

    #[graphql(name = "attributes")]
    pub attributes: Option<Vec<AttributeValueInput>>,

    #[graphql(name = "redirectUrl")]
    pub redirect_url: Option<String>,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "UserSortingInput")]
pub struct UserSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: UserSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "VoucherChannelListingAddInput")]
pub struct VoucherChannelListingAddInput {

    #[graphql(name = "channelId")]
    pub channel_id: ID,

    #[graphql(name = "discountValue")]
    pub discount_value: Option<GenPositiveDecimal>,

    #[graphql(name = "minAmountSpent")]
    pub min_amount_spent: Option<GenPositiveDecimal>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "VoucherChannelListingInput")]
pub struct VoucherChannelListingInput {

    #[graphql(name = "addChannels")]
    pub add_channels: Option<Vec<VoucherChannelListingAddInput>>,

    #[graphql(name = "removeChannels")]
    pub remove_channels: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "VoucherFilterInput")]
pub struct VoucherFilterInput {

    #[graphql(name = "status")]
    pub status: Option<Vec<DiscountStatusEnum>>,

    #[graphql(name = "timesUsed")]
    pub times_used: Option<IntRangeInput>,

    #[graphql(name = "discountType")]
    pub discount_type: Option<Vec<VoucherDiscountType>>,

    #[graphql(name = "started")]
    pub started: Option<DateTimeRangeInput>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "VoucherInput")]
pub struct VoucherInput {

    #[graphql(name = "type")]
    pub r#type: Option<VoucherTypeEnum>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "addCodes")]
    pub add_codes: Option<Vec<String>>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "discountValueType")]
    pub discount_value_type: Option<DiscountValueTypeEnum>,

    #[graphql(name = "products")]
    pub products: Option<Vec<ID>>,

    #[graphql(name = "variants")]
    pub variants: Option<Vec<ID>>,

    #[graphql(name = "collections")]
    pub collections: Option<Vec<ID>>,

    #[graphql(name = "categories")]
    pub categories: Option<Vec<ID>>,

    #[graphql(name = "minCheckoutItemsQuantity")]
    pub min_checkout_items_quantity: Option<i32>,

    #[graphql(name = "countries")]
    pub countries: Option<Vec<String>>,

    #[graphql(name = "applyOncePerOrder")]
    pub apply_once_per_order: Option<bool>,

    #[graphql(name = "applyOncePerCustomer")]
    pub apply_once_per_customer: Option<bool>,

    #[graphql(name = "onlyForStaff")]
    pub only_for_staff: Option<bool>,

    #[graphql(name = "singleUse")]
    pub single_use: Option<bool>,

    #[graphql(name = "usageLimit")]
    pub usage_limit: Option<i32>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "VoucherSortingInput")]
pub struct VoucherSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "channel")]
    pub channel: Option<String>,

    #[graphql(name = "field")]
    pub field: VoucherSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WarehouseCreateInput")]
pub struct WarehouseCreateInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "name")]
    pub name: String,

    #[graphql(name = "address")]
    pub address: AddressInput,

    #[graphql(name = "shippingZones")]
    pub shipping_zones: Option<Vec<ID>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WarehouseFilterInput")]
pub struct WarehouseFilterInput {

    #[graphql(name = "clickAndCollectOption")]
    pub click_and_collect_option: Option<WarehouseClickAndCollectOptionEnum>,

    #[graphql(name = "metadata")]
    pub metadata: Option<Vec<MetadataFilter>>,

    #[graphql(name = "search")]
    pub search: Option<String>,

    #[graphql(name = "ids")]
    pub ids: Option<Vec<ID>>,

    #[graphql(name = "isPrivate")]
    pub is_private: Option<bool>,

    #[graphql(name = "channels")]
    pub channels: Option<Vec<ID>>,

    #[graphql(name = "slugs")]
    pub slugs: Option<Vec<String>>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WarehouseSortingInput")]
pub struct WarehouseSortingInput {

    #[graphql(name = "direction")]
    pub direction: OrderDirection,

    #[graphql(name = "field")]
    pub field: WarehouseSortField,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WarehouseUpdateInput")]
pub struct WarehouseUpdateInput {

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "address")]
    pub address: Option<AddressInput>,

    #[graphql(name = "clickAndCollectOption")]
    pub click_and_collect_option: Option<WarehouseClickAndCollectOptionEnum>,

    #[graphql(name = "isPrivate")]
    pub is_private: Option<bool>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WebhookCreateInput")]
pub struct WebhookCreateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "identifier")]
    pub identifier: Option<String>,

    #[graphql(name = "targetUrl")]
    pub target_url: Option<String>,

    #[graphql(name = "events")]
    pub events: Option<Vec<WebhookEventTypeEnum>>,

    #[graphql(name = "asyncEvents")]
    pub async_events: Option<Vec<WebhookEventTypeAsyncEnum>>,

    #[graphql(name = "syncEvents")]
    pub sync_events: Option<Vec<WebhookEventTypeSyncEnum>>,

    #[graphql(name = "app")]
    pub app: Option<ID>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "secretKey")]
    pub secret_key: Option<String>,

    #[graphql(name = "query")]
    pub query: Option<String>,

    #[graphql(name = "customHeaders")]
    pub custom_headers: Option<GenJSONString>,

    #[graphql(name = "payloadGeneration")]
    pub payload_generation: Option<WebhookPayloadGenerationEnum>,

}


#[derive(InputObject, Clone, Debug)]
#[graphql(name = "WebhookUpdateInput")]
pub struct WebhookUpdateInput {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "identifier")]
    pub identifier: Option<String>,

    #[graphql(name = "targetUrl")]
    pub target_url: Option<String>,

    #[graphql(name = "events")]
    pub events: Option<Vec<WebhookEventTypeEnum>>,

    #[graphql(name = "asyncEvents")]
    pub async_events: Option<Vec<WebhookEventTypeAsyncEnum>>,

    #[graphql(name = "syncEvents")]
    pub sync_events: Option<Vec<WebhookEventTypeSyncEnum>>,

    #[graphql(name = "app")]
    pub app: Option<ID>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "secretKey")]
    pub secret_key: Option<String>,

    #[graphql(name = "query")]
    pub query: Option<String>,

    #[graphql(name = "customHeaders")]
    pub custom_headers: Option<GenJSONString>,

    #[graphql(name = "payloadGeneration")]
    pub payload_generation: Option<WebhookPayloadGenerationEnum>,

}
