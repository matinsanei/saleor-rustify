//! GraphQL Output Object, SimpleObject, ComplexObject, Union, and Interface types.

use async_graphql::*;
use chrono::{DateTime, Utc};

use super::enums::*;
use super::inputs::*;
use super::scalars::*;


#[derive(SimpleObject, Clone)]
#[graphql(name = "AccountUpdate")]
pub struct AccountUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

    #[graphql(name = "user")]
    pub user: Option<User>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AddressCreate")]
pub struct AddressCreate {

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

    #[graphql(name = "address")]
    pub address: Option<crate::order::GqlAddress>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AddressDelete")]
pub struct AddressDelete {

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AddressSetDefault")]
pub struct AddressSetDefault {

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AddressUpdate")]
pub struct AddressUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

    #[graphql(name = "address")]
    pub address: Option<crate::order::GqlAddress>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AddressValidationData")]
pub struct AddressValidationData {

    #[graphql(name = "allowedFields")]
    pub allowed_fields: Vec<String>,

    #[graphql(name = "countryAreaChoices")]
    pub country_area_choices: Vec<ChoiceValue>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Allocation")]
pub struct Allocation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "App", complex)]
pub struct App {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "identifier")]
    pub identifier: Option<String>,

    #[graphql(name = "permissions")]
    pub permissions: Vec<crate::commerce::GqlPermission>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "tokens")]
    pub tokens: Vec<AppToken>,

    #[graphql(name = "webhooks")]
    pub webhooks: Vec<Webhook>,

    #[graphql(name = "aboutApp")]
    pub about_app: Option<String>,

    #[graphql(name = "dataPrivacyUrl")]
    pub data_privacy_url: Option<String>,

    #[graphql(name = "homepageUrl")]
    pub homepage_url: Option<String>,

    #[graphql(name = "supportUrl")]
    pub support_url: Option<String>,

    #[graphql(name = "appUrl")]
    pub app_url: Option<String>,

    #[graphql(name = "manifestUrl")]
    pub manifest_url: Option<String>,

    #[graphql(name = "version")]
    pub version: Option<String>,

    #[graphql(name = "accessToken")]
    pub access_token: Option<String>,

    #[graphql(name = "author")]
    pub author: Option<String>,

    #[graphql(name = "brand")]
    pub brand: Option<crate::apps::GqlAppBrand>,

    #[graphql(name = "deprecationReason")]
    pub deprecation_reason: Option<String>,

}


#[ComplexObject]
impl App {

    #[graphql(name = "problems")]
    async fn problems(&self, #[graphql(name = "limit")] _arg_limit: Option<i32>) -> Vec<AppProblem> {

        vec![]

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppActivate")]
pub struct AppActivate {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppCountableEdge")]
pub struct AppCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<App>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppCreate")]
pub struct AppCreate {

    #[graphql(name = "authToken")]
    pub auth_token: Option<String>,

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "app")]
    pub app: Option<App>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppDeactivate")]
pub struct AppDeactivate {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppDelete")]
pub struct AppDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "app")]
    pub app: Option<App>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppDeleteFailedInstallation")]
pub struct AppDeleteFailedInstallation {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "appInstallation")]
    pub app_installation: Option<AppInstallation>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppError")]
pub struct AppError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "permissions")]
    pub permissions: Vec<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppExtensionCountableEdge")]
pub struct AppExtensionCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<crate::apps::GqlAppExtension>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppFetchManifest")]
pub struct AppFetchManifest {

    #[graphql(name = "manifest")]
    pub manifest: Option<Manifest>,

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppInstall")]
pub struct AppInstall {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "appInstallation")]
    pub app_installation: Option<AppInstallation>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppInstallation", complex)]
pub struct AppInstallation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "appName")]
    pub app_name: Option<String>,

    #[graphql(name = "manifestUrl")]
    pub manifest_url: Option<String>,

    #[graphql(name = "brand")]
    pub brand: Option<crate::apps::GqlAppBrand>,

}


#[ComplexObject]
impl AppInstallation {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppManifestBrand")]
pub struct AppManifestBrand {

    #[graphql(name = "logo")]
    pub logo: Option<AppManifestBrandLogo>,

}


#[derive(Clone, Default)]
pub struct AppManifestBrandLogo;


#[Object(name = "AppManifestBrandLogo")]
impl AppManifestBrandLogo {

    async fn default(&self, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<crate::apps::IconThumbnailFormatEnum>) -> Option<String> {

        None

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppManifestExtension")]
pub struct AppManifestExtension {

    #[graphql(name = "permissions")]
    pub permissions: Vec<crate::commerce::GqlPermission>,

    #[graphql(name = "label")]
    pub label: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "mountName")]
    pub mount_name: Option<String>,

    #[graphql(name = "targetName")]
    pub target_name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppProblem")]
pub struct AppProblem {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "isCritical")]
    pub is_critical: Option<bool>,

    #[graphql(name = "dismissed")]
    pub dismissed: Option<AppProblemDismissed>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "key")]
    pub key: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppProblemDismiss")]
pub struct AppProblemDismiss {

    #[graphql(name = "errors")]
    pub errors: Vec<AppProblemDismissError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppProblemDismissError")]
pub struct AppProblemDismissError {

    #[graphql(name = "message")]
    pub message: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppProblemDismissed")]
pub struct AppProblemDismissed {

    #[graphql(name = "by")]
    pub by: Option<String>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppRetryInstall")]
pub struct AppRetryInstall {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "appInstallation")]
    pub app_installation: Option<AppInstallation>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppToken")]
pub struct AppToken {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "authToken")]
    pub auth_token: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppTokenCreate")]
pub struct AppTokenCreate {

    #[graphql(name = "authToken")]
    pub auth_token: Option<String>,

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "appToken")]
    pub app_token: Option<AppToken>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppTokenDelete")]
pub struct AppTokenDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "appToken")]
    pub app_token: Option<AppToken>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AppUpdate")]
pub struct AppUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<AppError>,

    #[graphql(name = "app")]
    pub app: Option<App>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedBooleanAttribute", complex)]
pub struct AssignedBooleanAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<bool>,

}


#[ComplexObject]
impl AssignedBooleanAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedChoiceAttributeValue")]
pub struct AssignedChoiceAttributeValue {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedDateAttribute", complex)]
pub struct AssignedDateAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<DateTime<Utc>>,

}


#[ComplexObject]
impl AssignedDateAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedDateTimeAttribute", complex)]
pub struct AssignedDateTimeAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<DateTime<Utc>>,

}


#[ComplexObject]
impl AssignedDateTimeAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedFileAttribute", complex)]
pub struct AssignedFileAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<File>,

}


#[ComplexObject]
impl AssignedFileAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiCategoryReferenceAttribute", complex)]
pub struct AssignedMultiCategoryReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<Category>,

}


#[ComplexObject]
impl AssignedMultiCategoryReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiChoiceAttribute", complex)]
pub struct AssignedMultiChoiceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<AssignedChoiceAttributeValue>,

}


#[ComplexObject]
impl AssignedMultiChoiceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiCollectionReferenceAttribute", complex)]
pub struct AssignedMultiCollectionReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<Collection>,

}


#[ComplexObject]
impl AssignedMultiCollectionReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiPageReferenceAttribute", complex)]
pub struct AssignedMultiPageReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<Page>,

}


#[ComplexObject]
impl AssignedMultiPageReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiProductReferenceAttribute", complex)]
pub struct AssignedMultiProductReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<Product>,

}


#[ComplexObject]
impl AssignedMultiProductReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedMultiProductVariantReferenceAttribute", complex)]
pub struct AssignedMultiProductVariantReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Vec<ProductVariant>,

}


#[ComplexObject]
impl AssignedMultiProductVariantReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedNumericAttribute", complex)]
pub struct AssignedNumericAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<f64>,

}


#[ComplexObject]
impl AssignedNumericAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedPlainTextAttribute", complex)]
pub struct AssignedPlainTextAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<String>,

}


#[ComplexObject]
impl AssignedPlainTextAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSingleCategoryReferenceAttribute", complex)]
pub struct AssignedSingleCategoryReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<Category>,

}


#[ComplexObject]
impl AssignedSingleCategoryReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSingleChoiceAttribute", complex)]
pub struct AssignedSingleChoiceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<AssignedChoiceAttributeValue>,

}


#[ComplexObject]
impl AssignedSingleChoiceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSingleCollectionReferenceAttribute", complex)]
pub struct AssignedSingleCollectionReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<Collection>,

}


#[ComplexObject]
impl AssignedSingleCollectionReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSinglePageReferenceAttribute", complex)]
pub struct AssignedSinglePageReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<Page>,

}


#[ComplexObject]
impl AssignedSinglePageReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSingleProductReferenceAttribute", complex)]
pub struct AssignedSingleProductReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<Product>,

}


#[ComplexObject]
impl AssignedSingleProductReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSingleProductVariantReferenceAttribute", complex)]
pub struct AssignedSingleProductVariantReferenceAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<ProductVariant>,

}


#[ComplexObject]
impl AssignedSingleProductVariantReferenceAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSwatchAttribute", complex)]
pub struct AssignedSwatchAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<AssignedSwatchAttributeValue>,

}


#[ComplexObject]
impl AssignedSwatchAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedSwatchAttributeValue")]
pub struct AssignedSwatchAttributeValue {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedTextAttribute", complex)]
pub struct AssignedTextAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "value")]
    pub value: Option<serde_json::Value>,

}


#[ComplexObject]
impl AssignedTextAttribute {

    pub async fn gen_iface_attribute(&self) -> Option<Attribute> {

        self.attribute.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AssignedVariantAttribute")]
pub struct AssignedVariantAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "variantSelection")]
    pub variant_selection: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Attribute", complex)]
pub struct Attribute {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "inputType")]
    pub input_type: Option<String>,

    #[graphql(name = "entityType")]
    pub entity_type: Option<String>,

    #[graphql(name = "referenceTypes")]
    pub reference_types: Vec<ReferenceType>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "unit")]
    pub unit: Option<String>,

    #[graphql(name = "valueRequired")]
    pub value_required: Option<bool>,

    #[graphql(name = "visibleInStorefront")]
    pub visible_in_storefront: Option<bool>,

    #[graphql(name = "filterableInStorefront")]
    pub filterable_in_storefront: Option<bool>,

    #[graphql(name = "availableInGrid")]
    pub available_in_grid: Option<bool>,

    #[graphql(name = "storefrontSearchPosition")]
    pub storefront_search_position: Option<i32>,

    #[graphql(name = "withChoices")]
    pub with_choices: Option<bool>,

}


#[ComplexObject]
impl Attribute {

    #[graphql(name = "choices")]
    async fn choices(&self, ctx: &Context<'_>, #[graphql(name = "sortBy")] _arg_sort_by: Option<AttributeChoicesSortingInput>, #[graphql(name = "filter")] _arg_filter: Option<AttributeValueFilterInput>, #[graphql(name = "where")] _arg_where: Option<AttributeValueWhereInput>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<AttributeValueCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        let search = _arg_search.clone();
        crate::catalog::attribute_choices(&db, &gid, search, _arg_first.clone(), _arg_after.clone()).await
    }

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<AttributeTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::attribute_translation(&db, eid, lang).await
    }

    }

    #[graphql(name = "productTypes")]
    async fn product_types(&self, ctx: &Context<'_>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ProductTypeCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::attribute_assigned_types(&db, &gid, false).await
    }

    }

    #[graphql(name = "productVariantTypes")]
    async fn product_variant_types(&self, ctx: &Context<'_>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ProductTypeCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::attribute_assigned_types(&db, &gid, true).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeBulkDelete")]
pub struct AttributeBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeCountableConnection")]
pub struct AttributeCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<AttributeCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeCountableEdge")]
pub struct AttributeCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Attribute>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeCreate")]
pub struct AttributeCreate {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeDelete")]
pub struct AttributeDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeError")]
pub struct AttributeError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeReorderValues")]
pub struct AttributeReorderValues {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeTranslatableContent", complex)]
pub struct AttributeTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

}


#[ComplexObject]
impl AttributeTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<AttributeTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.attribute.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::attribute_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeTranslate")]
pub struct AttributeTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeTranslation")]
pub struct AttributeTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeUpdate")]
pub struct AttributeUpdate {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValue", complex)]
pub struct AttributeValue {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<String>,

    #[graphql(name = "inputType")]
    pub input_type: Option<String>,

    #[graphql(name = "reference")]
    pub reference: Option<ID>,

    #[graphql(name = "file")]
    pub file: Option<File>,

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


#[ComplexObject]
impl AttributeValue {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<AttributeValueTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::attribute_value_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueBulkDelete")]
pub struct AttributeValueBulkDelete {

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueCountableConnection")]
pub struct AttributeValueCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<AttributeValueCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueCountableEdge")]
pub struct AttributeValueCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<AttributeValue>,

    #[graphql(name = "cursor")]
    pub cursor: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueCreate")]
pub struct AttributeValueCreate {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueDelete")]
pub struct AttributeValueDelete {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueTranslatableContent", complex)]
pub struct AttributeValueTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

    #[graphql(name = "attributeValue")]
    pub attribute_value: Option<AttributeValue>,

    #[graphql(name = "attribute")]
    pub attribute: Option<AttributeTranslatableContent>,

}


#[ComplexObject]
impl AttributeValueTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<AttributeValueTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.attribute_value.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::attribute_value_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueTranslate")]
pub struct AttributeValueTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "attributeValue")]
    pub attribute_value: Option<AttributeValue>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueTranslation")]
pub struct AttributeValueTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "richText")]
    pub rich_text: Option<GenJSONString>,

    #[graphql(name = "plainText")]
    pub plain_text: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "AttributeValueUpdate")]
pub struct AttributeValueUpdate {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "errors")]
    pub errors: Vec<AttributeError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "BulkProductError")]
pub struct BulkProductError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "index")]
    pub index: Option<i32>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "BulkStockError")]
pub struct BulkStockError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "index")]
    pub index: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CardPaymentMethodDetails", complex)]
pub struct CardPaymentMethodDetails {

    #[graphql(name = "name")]
    pub name: Option<String>,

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


#[ComplexObject]
impl CardPaymentMethodDetails {

    pub async fn gen_iface_name(&self) -> Option<String> {

        self.name.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Category", complex)]
pub struct Category {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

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

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "parent")]
    pub parent: Option<Box<Category>>,

    #[graphql(name = "level")]
    pub level: Option<i32>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[ComplexObject]
impl Category {

    #[graphql(name = "ancestors")]
    async fn ancestors(&self, ctx: &Context<'_>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CategoryCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::category_ancestors(&db, &gid, _arg_first.clone()).await
    }

    }

    #[graphql(name = "products")]
    async fn products(&self, ctx: &Context<'_>, #[graphql(name = "filter")] _arg_filter: Option<ProductFilterInput>, #[graphql(name = "where")] _arg_where: Option<ProductWhereInput>, #[graphql(name = "sortBy")] _arg_sort_by: Option<ProductOrder>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "channel")] _arg_channel: Option<String>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::catalog::GqlProductConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::category_products(&db, &gid).await
    }

    }

    #[graphql(name = "children")]
    async fn children(&self, ctx: &Context<'_>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CategoryCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::category_children(&db, &gid, _arg_first.clone(), _arg_after.clone()).await
    }

    }

    #[graphql(name = "backgroundImage")]
    async fn background_image(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<crate::account::GqlImage> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::category_bg_image(&db, &gid).await
    }

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<CategoryTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::category_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryBulkDelete")]
pub struct CategoryBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryCountableConnection")]
pub struct CategoryCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<CategoryCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryCountableEdge")]
pub struct CategoryCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Box<Category>>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryCreate")]
pub struct CategoryCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryDelete")]
pub struct CategoryDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryTranslatableContent", complex)]
pub struct CategoryTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

}


#[ComplexObject]
impl CategoryTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<CategoryTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.category.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::category_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryTranslate")]
pub struct CategoryTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryTranslation")]
pub struct CategoryTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CategoryUpdate")]
pub struct CategoryUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Channel", complex)]
pub struct Channel {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "currencyCode")]
    pub currency_code: Option<String>,

    #[graphql(name = "hasOrders")]
    pub has_orders: Option<bool>,

    #[graphql(name = "defaultCountry")]
    pub default_country: Option<crate::common::GqlCountryDisplay>,

    #[graphql(name = "warehouses")]
    pub warehouses: Vec<Warehouse>,

    #[graphql(name = "stockSettings")]
    pub stock_settings: Option<crate::common::GqlStockSettings>,

    #[graphql(name = "orderSettings")]
    pub order_settings: Option<OrderSettings>,

    #[graphql(name = "checkoutSettings")]
    pub checkout_settings: Option<CheckoutSettings>,

    #[graphql(name = "paymentSettings")]
    pub payment_settings: Option<PaymentSettings>,

    #[graphql(name = "taxConfiguration")]
    pub tax_configuration: Option<TaxConfiguration>,

}


#[ComplexObject]
impl Channel {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelActivate")]
pub struct ChannelActivate {

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelCreate")]
pub struct ChannelCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelDeactivate")]
pub struct ChannelDeactivate {

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelDelete")]
pub struct ChannelDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelError")]
pub struct ChannelError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelReorderWarehouses")]
pub struct ChannelReorderWarehouses {

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChannelUpdate")]
pub struct ChannelUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ChannelError>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Checkout")]
pub struct Checkout {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CheckoutCountableConnection")]
pub struct CheckoutCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<CheckoutCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CheckoutCountableEdge")]
pub struct CheckoutCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Checkout>,

    #[graphql(name = "cursor")]
    pub cursor: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CheckoutSettings")]
pub struct CheckoutSettings {

    #[graphql(name = "automaticallyCompleteFullyPaidCheckouts")]
    pub automatically_complete_fully_paid_checkouts: Option<bool>,

    #[graphql(name = "automaticCompletionDelay")]
    pub automatic_completion_delay: Option<i32>,

    #[graphql(name = "automaticCompletionCutOffDate")]
    pub automatic_completion_cut_off_date: Option<DateTime<Utc>>,

    #[graphql(name = "allowLegacyGiftCardUse")]
    pub allow_legacy_gift_card_use: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ChoiceValue")]
pub struct ChoiceValue {

    #[graphql(name = "raw")]
    pub raw: Option<String>,

    #[graphql(name = "verbose")]
    pub verbose: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Collection", complex)]
pub struct Collection {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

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

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<CollectionChannelListing>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[ComplexObject]
impl Collection {

    #[graphql(name = "products")]
    async fn products(&self, ctx: &Context<'_>, #[graphql(name = "filter")] _arg_filter: Option<ProductFilterInput>, #[graphql(name = "where")] _arg_where: Option<ProductWhereInput>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "sortBy")] _arg_sort_by: Option<ProductOrder>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::catalog::GqlProductConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::collection_products(&db, &gid, crate::catalog::request_channel(ctx).as_deref(), _arg_first.clone(), _arg_after.clone()).await
    }

    }

    #[graphql(name = "backgroundImage")]
    async fn background_image(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<crate::account::GqlImage> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::collection_bg_image(&db, &gid).await
    }

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<CollectionTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::collection_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionAddProducts")]
pub struct CollectionAddProducts {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionBulkDelete")]
pub struct CollectionBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionChannelListing")]
pub struct CollectionChannelListing {

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionChannelListingError")]
pub struct CollectionChannelListingError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionChannelListingUpdate")]
pub struct CollectionChannelListingUpdate {

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionChannelListingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionCountableConnection")]
pub struct CollectionCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<CollectionCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionCountableEdge")]
pub struct CollectionCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Collection>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionCreate")]
pub struct CollectionCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionDelete")]
pub struct CollectionDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionError")]
pub struct CollectionError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionRemoveProducts")]
pub struct CollectionRemoveProducts {

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionReorderProducts")]
pub struct CollectionReorderProducts {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionTranslatableContent", complex)]
pub struct CollectionTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

}


#[ComplexObject]
impl CollectionTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<CollectionTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.collection.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::collection_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionTranslate")]
pub struct CollectionTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionTranslation")]
pub struct CollectionTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "fullDescription")]
    pub full_description: Option<GenJSONString>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CollectionUpdate")]
pub struct CollectionUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<CollectionError>,

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ConfigurationItem")]
pub struct ConfigurationItem {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "helpText")]
    pub help_text: Option<String>,

    #[graphql(name = "label")]
    pub label: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerBulkDelete")]
pub struct CustomerBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerCreate")]
pub struct CustomerCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

    #[graphql(name = "user")]
    pub user: Option<User>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerDelete")]
pub struct CustomerDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerType", complex)]
pub struct CustomerType {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "isDefault")]
    pub is_default: Option<bool>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<Attribute>,

}


#[ComplexObject]
impl CustomerType {

    #[graphql(name = "privateMetadata")]
    async fn private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        vec![]

    }

    #[graphql(name = "availableAttributes")]
    async fn available_attributes(&self, #[graphql(name = "where")] _arg_where: Option<AttributeWhereInput>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<AttributeCountableConnection> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        vec![]

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeAssignAttributes")]
pub struct CustomerTypeAssignAttributes {

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeAssignAttributesError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeAssignAttributesError")]
pub struct CustomerTypeAssignAttributesError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeCountableConnection")]
pub struct CustomerTypeCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<CustomerTypeCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeCountableEdge")]
pub struct CustomerTypeCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<CustomerType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeCreate")]
pub struct CustomerTypeCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeCreateError>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeCreateError")]
pub struct CustomerTypeCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeDelete")]
pub struct CustomerTypeDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeDeleteError>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeDeleteError")]
pub struct CustomerTypeDeleteError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeReorderAttributes")]
pub struct CustomerTypeReorderAttributes {

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeReorderAttributesError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeReorderAttributesError")]
pub struct CustomerTypeReorderAttributesError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeUnassignAttributes")]
pub struct CustomerTypeUnassignAttributes {

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeUnassignAttributesError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeUnassignAttributesError")]
pub struct CustomerTypeUnassignAttributesError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeUpdate")]
pub struct CustomerTypeUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<CustomerTypeUpdateError>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerTypeUpdateError")]
pub struct CustomerTypeUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "CustomerUpdate")]
pub struct CustomerUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

    #[graphql(name = "user")]
    pub user: Option<User>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DeleteMetadata")]
pub struct DeleteMetadata {

    #[graphql(name = "errors")]
    pub errors: Vec<MetadataError>,

    #[graphql(name = "item")]
    pub item: Option<ObjectWithMetadata>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DeletePrivateMetadata")]
pub struct DeletePrivateMetadata {

    #[graphql(name = "errors")]
    pub errors: Vec<MetadataError>,

    #[graphql(name = "item")]
    pub item: Option<ObjectWithMetadata>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DiscountError")]
pub struct DiscountError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

    #[graphql(name = "voucherCodes")]
    pub voucher_codes: Vec<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Domain")]
pub struct Domain {

    #[graphql(name = "host")]
    pub host: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DraftOrderBulkDelete")]
pub struct DraftOrderBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DraftOrderComplete")]
pub struct DraftOrderComplete {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DraftOrderCreate")]
pub struct DraftOrderCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

    #[graphql(name = "order")]
    pub order: Option<Order>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DraftOrderDelete")]
pub struct DraftOrderDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "DraftOrderUpdate")]
pub struct DraftOrderUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

    #[graphql(name = "order")]
    pub order: Option<Order>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "EventDelivery", complex)]
pub struct EventDelivery {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "eventType")]
    pub event_type: Option<String>,

}


#[ComplexObject]
impl EventDelivery {

    #[graphql(name = "attempts")]
    async fn attempts(&self, #[graphql(name = "sortBy")] _arg_sort_by: Option<EventDeliveryAttemptSortingInput>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::apps::GqlEventDeliveryAttemptConnection> {

        None

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "EventDeliveryAttempt", complex)]
pub struct EventDeliveryAttempt {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "response")]
    pub response: Option<String>,

    #[graphql(name = "responseStatusCode")]
    pub response_status_code: Option<i32>,

    #[graphql(name = "status")]
    pub status: Option<String>,

}


#[ComplexObject]
impl EventDeliveryAttempt {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "EventDeliveryAttemptCountableEdge")]
pub struct EventDeliveryAttemptCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<EventDeliveryAttempt>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "EventDeliveryCountableEdge")]
pub struct EventDeliveryCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<EventDelivery>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExportError")]
pub struct ExportError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExportFile", complex)]
pub struct ExportFile {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

}


#[ComplexObject]
impl ExportFile {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExportProducts")]
pub struct ExportProducts {

    #[graphql(name = "exportFile")]
    pub export_file: Option<ExportFile>,

    #[graphql(name = "errors")]
    pub errors: Vec<ExportError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExternalAuthentication")]
pub struct ExternalAuthentication {

    #[graphql(name = "id")]
    pub id: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExternalAuthenticationUrl")]
pub struct ExternalAuthenticationUrl {

    #[graphql(name = "authenticationData")]
    pub authentication_data: Option<GenJSONString>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExternalLogout")]
pub struct ExternalLogout {

    #[graphql(name = "logoutData")]
    pub logout_data: Option<GenJSONString>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExternalObtainAccessTokens")]
pub struct ExternalObtainAccessTokens {

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "refreshToken")]
    pub refresh_token: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ExternalRefresh")]
pub struct ExternalRefresh {

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "refreshToken")]
    pub refresh_token: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "File")]
pub struct File {

    #[graphql(name = "url")]
    pub url: Option<String>,

    #[graphql(name = "contentType")]
    pub content_type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FileUpload")]
pub struct FileUpload {

    #[graphql(name = "uploadedFile")]
    pub uploaded_file: Option<File>,

    #[graphql(name = "errors")]
    pub errors: Vec<UploadError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Fulfillment", complex)]
pub struct Fulfillment {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "fulfillmentOrder")]
    pub fulfillment_order: Option<i32>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "trackingNumber")]
    pub tracking_number: Option<String>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "lines")]
    pub lines: Vec<FulfillmentLine>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

    #[graphql(name = "shippingRefundedAmount")]
    pub shipping_refunded_amount: Option<crate::common::Money>,

    #[graphql(name = "totalRefundedAmount")]
    pub total_refunded_amount: Option<crate::common::Money>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<Page>,

}


#[ComplexObject]
impl Fulfillment {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentApprove")]
pub struct FulfillmentApprove {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentCancel")]
pub struct FulfillmentCancel {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentLine")]
pub struct FulfillmentLine {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "orderLine")]
    pub order_line: Option<OrderLine>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<Page>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentRefundProducts")]
pub struct FulfillmentRefundProducts {

    #[graphql(name = "fulfillment")]
    pub fulfillment: Option<Fulfillment>,

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentReturnProducts")]
pub struct FulfillmentReturnProducts {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "replaceOrder")]
    pub replace_order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "FulfillmentUpdateTracking")]
pub struct FulfillmentUpdateTracking {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCard", complex)]
pub struct GiftCard {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "displayCode")]
    pub display_code: Option<String>,

    #[graphql(name = "last4CodeChars")]
    pub last4_code_chars: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "createdBy")]
    pub created_by: Option<Box<User>>,

    #[graphql(name = "createdByEmail")]
    pub created_by_email: Option<String>,

    #[graphql(name = "assignedTo")]
    pub assigned_to: Option<Box<User>>,

    #[graphql(name = "assignedToEmail")]
    pub assigned_to_email: Option<String>,

    #[graphql(name = "lastUsedOn")]
    pub last_used_on: Option<DateTime<Utc>>,

    #[graphql(name = "expiryDate")]
    pub expiry_date: Option<DateTime<Utc>>,

    #[graphql(name = "app")]
    pub app: Option<App>,

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "events")]
    pub events: Vec<GiftCardEvent>,

    #[graphql(name = "tags")]
    pub tags: Vec<GiftCardTag>,

    #[graphql(name = "boughtInChannel")]
    pub bought_in_channel: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "initialBalance")]
    pub initial_balance: Option<crate::common::Money>,

    #[graphql(name = "currentBalance")]
    pub current_balance: Option<crate::common::Money>,

}


#[ComplexObject]
impl GiftCard {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardActivate")]
pub struct GiftCardActivate {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardAddNote")]
pub struct GiftCardAddNote {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "event")]
    pub event: Option<GiftCardEvent>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardAssignUser")]
pub struct GiftCardAssignUser {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardBulkActivate")]
pub struct GiftCardBulkActivate {

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardBulkCreate")]
pub struct GiftCardBulkCreate {

    #[graphql(name = "giftCards")]
    pub gift_cards: Vec<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardBulkDeactivate")]
pub struct GiftCardBulkDeactivate {

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardBulkDelete")]
pub struct GiftCardBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardCountableConnection")]
pub struct GiftCardCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<GiftCardCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardCountableEdge")]
pub struct GiftCardCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<GiftCard>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardCreate")]
pub struct GiftCardCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardDeactivate")]
pub struct GiftCardDeactivate {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardDelete")]
pub struct GiftCardDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardError")]
pub struct GiftCardError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardEvent", complex)]
pub struct GiftCardEvent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "date")]
    pub date: Option<DateTime<Utc>>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<Box<User>>,

    #[graphql(name = "app")]
    pub app: Option<App>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "orderId")]
    pub order_id: Option<ID>,

    #[graphql(name = "orderNumber")]
    pub order_number: Option<String>,

    #[graphql(name = "tags")]
    pub tags: Vec<String>,

    #[graphql(name = "oldTags")]
    pub old_tags: Vec<String>,

    #[graphql(name = "balance")]
    pub balance: Option<GiftCardEventBalance>,

    #[graphql(name = "assignedTo")]
    pub assigned_to: Option<GiftCardEventAssignment>,

    #[graphql(name = "expiryDate")]
    pub expiry_date: Option<DateTime<Utc>>,

    #[graphql(name = "oldExpiryDate")]
    pub old_expiry_date: Option<DateTime<Utc>>,

}


#[ComplexObject]
impl GiftCardEvent {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardEventAssignment")]
pub struct GiftCardEventAssignment {

    #[graphql(name = "oldAssignedTo")]
    pub old_assigned_to: Option<Box<User>>,

    #[graphql(name = "currentAssignedTo")]
    pub current_assigned_to: Option<Box<User>>,

    #[graphql(name = "oldAssignedToEmail")]
    pub old_assigned_to_email: Option<String>,

    #[graphql(name = "currentAssignedToEmail")]
    pub current_assigned_to_email: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardEventBalance")]
pub struct GiftCardEventBalance {

    #[graphql(name = "initialBalance")]
    pub initial_balance: Option<crate::common::Money>,

    #[graphql(name = "currentBalance")]
    pub current_balance: Option<crate::common::Money>,

    #[graphql(name = "oldInitialBalance")]
    pub old_initial_balance: Option<crate::common::Money>,

    #[graphql(name = "oldCurrentBalance")]
    pub old_current_balance: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardPaymentMethodDetails", complex)]
pub struct GiftCardPaymentMethodDetails {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "brand")]
    pub brand: Option<String>,

    #[graphql(name = "lastChars")]
    pub last_chars: Option<String>,

    #[graphql(name = "isSaleorGiftcard")]
    pub is_saleor_giftcard: Option<bool>,

}


#[ComplexObject]
impl GiftCardPaymentMethodDetails {

    pub async fn gen_iface_name(&self) -> Option<String> {

        self.name.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardResend")]
pub struct GiftCardResend {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardSettings")]
pub struct GiftCardSettings {

    #[graphql(name = "expiryType")]
    pub expiry_type: Option<String>,

    #[graphql(name = "expiryPeriod")]
    pub expiry_period: Option<TimePeriod>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardSettingsError")]
pub struct GiftCardSettingsError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardSettingsUpdate")]
pub struct GiftCardSettingsUpdate {

    #[graphql(name = "giftCardSettings")]
    pub gift_card_settings: Option<GiftCardSettings>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardSettingsError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardTag")]
pub struct GiftCardTag {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardTagCountableConnection")]
pub struct GiftCardTagCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<GiftCardTagCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardTagCountableEdge")]
pub struct GiftCardTagCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<GiftCardTag>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardUnassignUser")]
pub struct GiftCardUnassignUser {

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GiftCardUpdate")]
pub struct GiftCardUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<GiftCardError>,

    #[graphql(name = "giftCard")]
    pub gift_card: Option<GiftCard>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Group", complex)]
pub struct Group {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "users")]
    pub users: Vec<Box<User>>,

    #[graphql(name = "permissions")]
    pub permissions: Vec<crate::commerce::GqlPermission>,

    #[graphql(name = "userCanManage")]
    pub user_can_manage: Option<bool>,

    #[graphql(name = "accessibleChannels")]
    pub accessible_channels: Vec<Channel>,

    #[graphql(name = "restrictedAccessToChannels")]
    pub restricted_access_to_channels: Option<bool>,

}


#[ComplexObject]
impl Group {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GroupCountableConnection")]
pub struct GroupCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<GroupCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "GroupCountableEdge")]
pub struct GroupCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Group>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Invoice", complex)]
pub struct Invoice {

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "number")]
    pub number: Option<String>,

    #[graphql(name = "url")]
    pub url: Option<String>,

}


#[ComplexObject]
impl Invoice {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "InvoiceError")]
pub struct InvoiceError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "InvoiceRequest")]
pub struct InvoiceRequest {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<InvoiceError>,

    #[graphql(name = "invoice")]
    pub invoice: Option<Invoice>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "InvoiceSendNotification")]
pub struct InvoiceSendNotification {

    #[graphql(name = "errors")]
    pub errors: Vec<InvoiceError>,

    #[graphql(name = "invoice")]
    pub invoice: Option<Invoice>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Manifest")]
pub struct Manifest {

    #[graphql(name = "identifier")]
    pub identifier: Option<String>,

    #[graphql(name = "version")]
    pub version: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "about")]
    pub about: Option<String>,

    #[graphql(name = "permissions")]
    pub permissions: Vec<crate::commerce::GqlPermission>,

    #[graphql(name = "appUrl")]
    pub app_url: Option<String>,

    #[graphql(name = "tokenTargetUrl")]
    pub token_target_url: Option<String>,

    #[graphql(name = "dataPrivacy")]
    pub data_privacy: Option<String>,

    #[graphql(name = "dataPrivacyUrl")]
    pub data_privacy_url: Option<String>,

    #[graphql(name = "homepageUrl")]
    pub homepage_url: Option<String>,

    #[graphql(name = "supportUrl")]
    pub support_url: Option<String>,

    #[graphql(name = "extensions")]
    pub extensions: Vec<AppManifestExtension>,

    #[graphql(name = "brand")]
    pub brand: Option<AppManifestBrand>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Menu", complex)]
pub struct Menu {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "items")]
    pub items: Vec<MenuItem>,

}


#[ComplexObject]
impl Menu {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuBulkDelete")]
pub struct MenuBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuCountableConnection")]
pub struct MenuCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<MenuCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuCountableEdge")]
pub struct MenuCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Menu>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuCreate")]
pub struct MenuCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

    #[graphql(name = "menu")]
    pub menu: Option<Menu>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuDelete")]
pub struct MenuDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuError")]
pub struct MenuError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItem", complex)]
pub struct MenuItem {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "menu")]
    pub menu: Option<Box<Menu>>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

    #[graphql(name = "collection")]
    pub collection: Option<Collection>,

    #[graphql(name = "page")]
    pub page: Option<Page>,

    #[graphql(name = "level")]
    pub level: Option<i32>,

    #[graphql(name = "children")]
    pub children: Vec<Box<MenuItem>>,

    #[graphql(name = "url")]
    pub url: Option<String>,

}


#[ComplexObject]
impl MenuItem {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<MenuItemTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::menu_item_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemBulkDelete")]
pub struct MenuItemBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemCreate")]
pub struct MenuItemCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

    #[graphql(name = "menuItem")]
    pub menu_item: Option<MenuItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemMove")]
pub struct MenuItemMove {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemTranslatableContent", complex)]
pub struct MenuItemTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "menuItem")]
    pub menu_item: Option<MenuItem>,

}


#[ComplexObject]
impl MenuItemTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<MenuItemTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.menu_item.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::menu_item_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemTranslate")]
pub struct MenuItemTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "menuItem")]
    pub menu_item: Option<MenuItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemTranslation")]
pub struct MenuItemTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuItemUpdate")]
pub struct MenuItemUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

    #[graphql(name = "menuItem")]
    pub menu_item: Option<MenuItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MenuUpdate")]
pub struct MenuUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<MenuError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MetadataError")]
pub struct MetadataError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "MoneyRange")]
pub struct MoneyRange {

    #[graphql(name = "start")]
    pub start: Option<crate::common::Money>,

    #[graphql(name = "stop")]
    pub stop: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Order", complex)]
pub struct Order {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "billingAddress")]
    pub billing_address: Option<crate::order::GqlAddress>,

    #[graphql(name = "shippingAddress")]
    pub shipping_address: Option<crate::order::GqlAddress>,

    #[graphql(name = "shippingMethodName")]
    pub shipping_method_name: Option<String>,

    #[graphql(name = "collectionPointName")]
    pub collection_point_name: Option<String>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "fulfillments")]
    pub fulfillments: Vec<Fulfillment>,

    #[graphql(name = "lines")]
    pub lines: Vec<OrderLine>,

    #[graphql(name = "actions")]
    pub actions: Vec<String>,

    #[graphql(name = "shippingMethods")]
    pub shipping_methods: Vec<ShippingMethod>,

    #[graphql(name = "invoices")]
    pub invoices: Vec<Invoice>,

    #[graphql(name = "number")]
    pub number: Option<String>,

    #[graphql(name = "isPaid")]
    pub is_paid: Option<bool>,

    #[graphql(name = "paymentStatus")]
    pub payment_status: Option<String>,

    #[graphql(name = "authorizeStatus")]
    pub authorize_status: Option<String>,

    #[graphql(name = "chargeStatus")]
    pub charge_status: Option<String>,

    #[graphql(name = "transactions")]
    pub transactions: Vec<TransactionItem>,

    #[graphql(name = "payments")]
    pub payments: Vec<Payment>,

    #[graphql(name = "total")]
    pub total: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "undiscountedTotal")]
    pub undiscounted_total: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethod>,

    #[graphql(name = "shippingPrice")]
    pub shipping_price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<String>,

    #[graphql(name = "giftCards")]
    pub gift_cards: Vec<GiftCard>,

    #[graphql(name = "customerNote")]
    pub customer_note: Option<String>,

    #[graphql(name = "subtotal")]
    pub subtotal: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "totalAuthorized")]
    pub total_authorized: Option<crate::common::Money>,

    #[graphql(name = "totalCharged")]
    pub total_charged: Option<crate::common::Money>,

    #[graphql(name = "totalCanceled")]
    pub total_canceled: Option<crate::common::Money>,

    #[graphql(name = "events")]
    pub events: Vec<OrderEvent>,

    #[graphql(name = "totalBalance")]
    pub total_balance: Option<crate::common::Money>,

    #[graphql(name = "userEmail")]
    pub user_email: Option<String>,

    #[graphql(name = "isShippingRequired")]
    pub is_shipping_required: Option<bool>,

    #[graphql(name = "deliveryMethod")]
    pub delivery_method: Option<DeliveryMethod>,

    #[graphql(name = "discounts")]
    pub discounts: Vec<OrderDiscount>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "grantedRefunds")]
    pub granted_refunds: Vec<OrderGrantedRefund>,

    #[graphql(name = "totalGrantedRefund")]
    pub total_granted_refund: Option<crate::common::Money>,

    #[graphql(name = "totalRefunded")]
    pub total_refunded: Option<crate::common::Money>,

    #[graphql(name = "totalRefundPending")]
    pub total_refund_pending: Option<crate::common::Money>,

    #[graphql(name = "totalAuthorizePending")]
    pub total_authorize_pending: Option<crate::common::Money>,

    #[graphql(name = "totalChargePending")]
    pub total_charge_pending: Option<crate::common::Money>,

    #[graphql(name = "totalCancelPending")]
    pub total_cancel_pending: Option<crate::common::Money>,

    #[graphql(name = "totalRemainingGrant")]
    pub total_remaining_grant: Option<crate::common::Money>,

}


#[ComplexObject]
impl Order {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderCancel")]
pub struct OrderCancel {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderCapture")]
pub struct OrderCapture {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderConfirm")]
pub struct OrderConfirm {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderCountableEdge")]
pub struct OrderCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Order>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderDiscount", complex)]
pub struct OrderDiscount {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "translatedName")]
    pub translated_name: Option<String>,

    #[graphql(name = "valueType")]
    pub value_type: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<GenPositiveDecimal>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "amount")]
    pub amount: Option<crate::common::Money>,

    #[graphql(name = "total")]
    pub total: Option<crate::common::Money>,

}


#[ComplexObject]
impl OrderDiscount {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderDiscountAdd")]
pub struct OrderDiscountAdd {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderDiscountDelete")]
pub struct OrderDiscountDelete {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderDiscountUpdate")]
pub struct OrderDiscountUpdate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderError")]
pub struct OrderError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<ID>,

    #[graphql(name = "orderLines")]
    pub order_lines: Vec<ID>,

    #[graphql(name = "addressType")]
    pub address_type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderEvent", complex)]
pub struct OrderEvent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "date")]
    pub date: Option<DateTime<Utc>>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "app")]
    pub app: Option<App>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "emailType")]
    pub email_type: Option<String>,

    #[graphql(name = "amount")]
    pub amount: Option<f64>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "composedId")]
    pub composed_id: Option<String>,

    #[graphql(name = "orderNumber")]
    pub order_number: Option<String>,

    #[graphql(name = "invoiceNumber")]
    pub invoice_number: Option<String>,

    #[graphql(name = "lines")]
    pub lines: Vec<OrderEventOrderLineObject>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

    #[graphql(name = "transactionReference")]
    pub transaction_reference: Option<String>,

    #[graphql(name = "shippingCostsIncluded")]
    pub shipping_costs_included: Option<bool>,

    #[graphql(name = "relatedOrder")]
    pub related_order: Option<Box<Order>>,

    #[graphql(name = "related")]
    pub related: Option<Box<OrderEvent>>,

    #[graphql(name = "discount")]
    pub discount: Option<OrderEventDiscountObject>,

}


#[ComplexObject]
impl OrderEvent {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderEventCountableConnection")]
pub struct OrderEventCountableConnection {

    #[graphql(name = "edges")]
    pub edges: Vec<OrderEventCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderEventCountableEdge")]
pub struct OrderEventCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<OrderEvent>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderEventDiscountObject")]
pub struct OrderEventDiscountObject {

    #[graphql(name = "valueType")]
    pub value_type: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<GenPositiveDecimal>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "amount")]
    pub amount: Option<crate::common::Money>,

    #[graphql(name = "oldValueType")]
    pub old_value_type: Option<String>,

    #[graphql(name = "oldValue")]
    pub old_value: Option<GenPositiveDecimal>,

    #[graphql(name = "oldAmount")]
    pub old_amount: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderEventOrderLineObject")]
pub struct OrderEventOrderLineObject {

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "orderLine")]
    pub order_line: Option<OrderLine>,

    #[graphql(name = "itemName")]
    pub item_name: Option<String>,

    #[graphql(name = "discount")]
    pub discount: Option<OrderEventDiscountObject>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderFulfill")]
pub struct OrderFulfill {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundCreate")]
pub struct OrderGrantRefundCreate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "grantedRefund")]
    pub granted_refund: Option<OrderGrantedRefund>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderGrantRefundCreateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundCreateError")]
pub struct OrderGrantRefundCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "lines")]
    pub lines: Vec<OrderGrantRefundCreateLineError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundCreateLineError")]
pub struct OrderGrantRefundCreateLineError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "lineId")]
    pub line_id: Option<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundUpdate")]
pub struct OrderGrantRefundUpdate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderGrantRefundUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundUpdateError")]
pub struct OrderGrantRefundUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "addLines")]
    pub add_lines: Vec<OrderGrantRefundUpdateLineError>,

    #[graphql(name = "removeLines")]
    pub remove_lines: Vec<OrderGrantRefundUpdateLineError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantRefundUpdateLineError")]
pub struct OrderGrantRefundUpdateLineError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "lineId")]
    pub line_id: Option<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantedRefund")]
pub struct OrderGrantedRefund {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "amount")]
    pub amount: Option<crate::common::Money>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<Page>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "app")]
    pub app: Option<App>,

    #[graphql(name = "shippingCostsIncluded")]
    pub shipping_costs_included: Option<bool>,

    #[graphql(name = "lines")]
    pub lines: Vec<OrderGrantedRefundLine>,

    #[graphql(name = "status")]
    pub status: Option<String>,

    #[graphql(name = "transactionEvents")]
    pub transaction_events: Vec<TransactionEvent>,

    #[graphql(name = "transaction")]
    pub transaction: Option<TransactionItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderGrantedRefundLine")]
pub struct OrderGrantedRefundLine {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "orderLine")]
    pub order_line: Option<OrderLine>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<Page>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLine", complex)]
pub struct OrderLine {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "productName")]
    pub product_name: Option<String>,

    #[graphql(name = "variantName")]
    pub variant_name: Option<String>,

    #[graphql(name = "productSku")]
    pub product_sku: Option<String>,

    #[graphql(name = "isShippingRequired")]
    pub is_shipping_required: Option<bool>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "quantityFulfilled")]
    pub quantity_fulfilled: Option<i32>,

    #[graphql(name = "taxRate")]
    pub tax_rate: Option<f64>,

    #[graphql(name = "unitPrice")]
    pub unit_price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "undiscountedUnitPrice")]
    pub undiscounted_unit_price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "unitDiscount")]
    pub unit_discount: Option<crate::common::Money>,

    #[graphql(name = "unitDiscountReason")]
    pub unit_discount_reason: Option<String>,

    #[graphql(name = "unitDiscountValue")]
    pub unit_discount_value: Option<GenPositiveDecimal>,

    #[graphql(name = "unitDiscountType")]
    pub unit_discount_type: Option<String>,

    #[graphql(name = "totalPrice")]
    pub total_price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "undiscountedTotalPrice")]
    pub undiscounted_total_price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "isPriceOverridden")]
    pub is_price_overridden: Option<bool>,

    #[graphql(name = "priceOverrideReason")]
    pub price_override_reason: Option<String>,

    #[graphql(name = "variant")]
    pub variant: Option<ProductVariant>,

    #[graphql(name = "allocations")]
    pub allocations: Vec<Allocation>,

    #[graphql(name = "quantityToFulfill")]
    pub quantity_to_fulfill: Option<i32>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

    #[graphql(name = "voucherCode")]
    pub voucher_code: Option<String>,

    #[graphql(name = "isGift")]
    pub is_gift: Option<bool>,

    #[graphql(name = "discounts")]
    pub discounts: Vec<OrderLineDiscount>,

}


#[ComplexObject]
impl OrderLine {

    #[graphql(name = "thumbnail")]
    async fn thumbnail(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<crate::account::GqlImage> {

        {
        use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let line_id = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        // OrderLine ids are Saleor globals ("OrderLine:<uuid>") or bare UUIDs.
        let variant_id: Option<i32> = match crate::common::parse_uuid_gid(&line_id) {
            Some(u) => saleor_rustify_db::entities::order_orderline::Entity::find()
                .select_only()
                .column(saleor_rustify_db::entities::order_orderline::Column::VariantId)
                .filter(saleor_rustify_db::entities::order_orderline::Column::Id.eq(u))
                .into_tuple::<Option<i32>>()
                .one(&db)
                .await
                .unwrap_or(None)
                .flatten(),
            None => None,
        };
        let pid: i32 = match variant_id {
            Some(vid) => saleor_rustify_db::entities::product_productvariant::Entity::find_by_id(vid)
                .one(&db)
                .await
                .unwrap_or(None)
                .map(|v| v.product_id)
                .unwrap_or(-1),
            None => -1,
        };
        let img: Option<(String, String)> = saleor_rustify_db::entities::product_productmedia::Entity::find()
            .select_only()
            .column(saleor_rustify_db::entities::product_productmedia::Column::Image)
            .column(saleor_rustify_db::entities::product_productmedia::Column::Alt)
            .filter(saleor_rustify_db::entities::product_productmedia::Column::ProductId.eq(pid))
            .order_by_asc(saleor_rustify_db::entities::product_productmedia::Column::SortOrder)
            .into_tuple()
            .all(&db)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(p, alt): (Option<String>, String)| p.map(|path| (path, alt)))
            .next();
        img.map(|(path, alt)| crate::account::GqlImage {
            url: crate::common::media_url(&path),
            alt: Some(alt),
        })
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLineDelete")]
pub struct OrderLineDelete {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLineDiscount")]
pub struct OrderLineDiscount {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "translatedName")]
    pub translated_name: Option<String>,

    #[graphql(name = "valueType")]
    pub value_type: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<GenPositiveDecimal>,

    #[graphql(name = "reason")]
    pub reason: Option<String>,

    #[graphql(name = "total")]
    pub total: Option<crate::common::Money>,

    #[graphql(name = "unit")]
    pub unit: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLineDiscountRemove")]
pub struct OrderLineDiscountRemove {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLineDiscountUpdate")]
pub struct OrderLineDiscountUpdate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLineUpdate")]
pub struct OrderLineUpdate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

    #[graphql(name = "orderLine")]
    pub order_line: Option<OrderLine>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderLinesCreate")]
pub struct OrderLinesCreate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderMarkAsPaid")]
pub struct OrderMarkAsPaid {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderNoteAdd")]
pub struct OrderNoteAdd {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderNoteAddError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderNoteAddError")]
pub struct OrderNoteAddError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderNoteUpdate")]
pub struct OrderNoteUpdate {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderNoteUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderNoteUpdateError")]
pub struct OrderNoteUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderRefund")]
pub struct OrderRefund {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderSettings")]
pub struct OrderSettings {

    #[graphql(name = "automaticallyConfirmAllNewOrders")]
    pub automatically_confirm_all_new_orders: Option<bool>,

    #[graphql(name = "automaticallyFulfillNonShippableGiftCard")]
    pub automatically_fulfill_non_shippable_gift_card: Option<bool>,

    #[graphql(name = "expireOrdersAfter")]
    pub expire_orders_after: Option<i32>,

    #[graphql(name = "markAsPaidStrategy")]
    pub mark_as_paid_strategy: Option<String>,

    #[graphql(name = "deleteExpiredOrdersAfter")]
    pub delete_expired_orders_after: Option<i32>,

    #[graphql(name = "allowUnpaidOrders")]
    pub allow_unpaid_orders: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderUpdate")]
pub struct OrderUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

    #[graphql(name = "order")]
    pub order: Option<Order>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderUpdateShipping")]
pub struct OrderUpdateShipping {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OrderVoid")]
pub struct OrderVoid {

    #[graphql(name = "order")]
    pub order: Option<Order>,

    #[graphql(name = "errors")]
    pub errors: Vec<OrderError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "OtherPaymentMethodDetails", complex)]
pub struct OtherPaymentMethodDetails {

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[ComplexObject]
impl OtherPaymentMethodDetails {

    pub async fn gen_iface_name(&self) -> Option<String> {

        self.name.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Page", complex)]
pub struct Page {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "content")]
    pub content: Option<GenJSONString>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<SelectedAttribute>,

}


#[ComplexObject]
impl Page {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<PageTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::page_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageAttributeAssign")]
pub struct PageAttributeAssign {

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageAttributeUnassign")]
pub struct PageAttributeUnassign {

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageBulkDelete")]
pub struct PageBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageBulkPublish")]
pub struct PageBulkPublish {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageCountableConnection")]
pub struct PageCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<PageCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageCountableEdge")]
pub struct PageCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Page>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageCreate")]
pub struct PageCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

    #[graphql(name = "page")]
    pub page: Option<Page>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageDelete")]
pub struct PageDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageError")]
pub struct PageError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTranslatableContent", complex)]
pub struct PageTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "page")]
    pub page: Option<Page>,

    #[graphql(name = "attributeValues")]
    pub attribute_values: Vec<AttributeValueTranslatableContent>,

}


#[ComplexObject]
impl PageTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<PageTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.page.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::page_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTranslate")]
pub struct PageTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "page")]
    pub page: Option<PageTranslatableContent>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTranslation")]
pub struct PageTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "title")]
    pub title: Option<String>,

    #[graphql(name = "content")]
    pub content: Option<GenJSONString>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageType", complex)]
pub struct PageType {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<Box<Attribute>>,

    #[graphql(name = "hasPages")]
    pub has_pages: Option<bool>,

}


#[ComplexObject]
impl PageType {

    #[graphql(name = "availableAttributes")]
    async fn available_attributes(&self, #[graphql(name = "filter")] _arg_filter: Option<AttributeFilterInput>, #[graphql(name = "where")] _arg_where: Option<AttributeWhereInput>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<Box<AttributeCountableConnection>> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeBulkDelete")]
pub struct PageTypeBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeCountableConnection")]
pub struct PageTypeCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<PageTypeCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeCountableEdge")]
pub struct PageTypeCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeCreate")]
pub struct PageTypeCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeDelete")]
pub struct PageTypeDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeReorderAttributes")]
pub struct PageTypeReorderAttributes {

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageTypeUpdate")]
pub struct PageTypeUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

    #[graphql(name = "pageType")]
    pub page_type: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PageUpdate")]
pub struct PageUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<PageError>,

    #[graphql(name = "page")]
    pub page: Option<Page>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PasswordChange")]
pub struct PasswordChange {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Payment", complex)]
pub struct Payment {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "gateway")]
    pub gateway: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "modified")]
    pub modified: Option<DateTime<Utc>>,

    #[graphql(name = "paymentMethodType")]
    pub payment_method_type: Option<String>,

    #[graphql(name = "actions")]
    pub actions: Vec<String>,

    #[graphql(name = "total")]
    pub total: Option<crate::common::Money>,

    #[graphql(name = "capturedAmount")]
    pub captured_amount: Option<crate::common::Money>,

    #[graphql(name = "transactions")]
    pub transactions: Vec<Transaction>,

    #[graphql(name = "availableCaptureAmount")]
    pub available_capture_amount: Option<crate::common::Money>,

    #[graphql(name = "availableRefundAmount")]
    pub available_refund_amount: Option<crate::common::Money>,

}


#[ComplexObject]
impl Payment {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PaymentGateway")]
pub struct PaymentGateway {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "id")]
    pub id: Option<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PaymentSettings")]
pub struct PaymentSettings {

    #[graphql(name = "defaultTransactionFlowStrategy")]
    pub default_transaction_flow_strategy: Option<String>,

    #[graphql(name = "releaseFundsForExpiredCheckouts")]
    pub release_funds_for_expired_checkouts: Option<bool>,

    #[graphql(name = "checkoutTtlBeforeReleasingFunds")]
    pub checkout_ttl_before_releasing_funds: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PermissionGroupCreate")]
pub struct PermissionGroupCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<PermissionGroupError>,

    #[graphql(name = "group")]
    pub group: Option<Group>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PermissionGroupDelete")]
pub struct PermissionGroupDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PermissionGroupError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PermissionGroupError")]
pub struct PermissionGroupError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PermissionGroupUpdate")]
pub struct PermissionGroupUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<PermissionGroupError>,

    #[graphql(name = "group")]
    pub group: Option<Group>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Plugin")]
pub struct Plugin {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

    #[graphql(name = "globalConfiguration")]
    pub global_configuration: Option<PluginConfiguration>,

    #[graphql(name = "channelConfigurations")]
    pub channel_configurations: Vec<PluginConfiguration>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PluginConfiguration")]
pub struct PluginConfiguration {

    #[graphql(name = "active")]
    pub active: Option<bool>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "configuration")]
    pub configuration: Vec<ConfigurationItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PluginCountableConnection")]
pub struct PluginCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<PluginCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PluginCountableEdge")]
pub struct PluginCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Plugin>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PluginError")]
pub struct PluginError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PluginUpdate")]
pub struct PluginUpdate {

    #[graphql(name = "plugin")]
    pub plugin: Option<Plugin>,

    #[graphql(name = "errors")]
    pub errors: Vec<PluginError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Product", complex)]
pub struct Product {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "category")]
    pub category: Option<Category>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,

    #[graphql(name = "weight")]
    pub weight: Option<Weight>,

    #[graphql(name = "defaultVariant")]
    pub default_variant: Option<ProductVariant>,

    #[graphql(name = "rating")]
    pub rating: Option<f64>,

    #[graphql(name = "isAvailable")]
    pub is_available: Option<bool>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<SelectedAttribute>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<ProductChannelListing>,

    #[graphql(name = "media")]
    pub media: Vec<ProductMedia>,

    #[graphql(name = "collections")]
    pub collections: Vec<Collection>,

    #[graphql(name = "availableForPurchaseAt")]
    pub available_for_purchase_at: Option<DateTime<Utc>>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

    #[graphql(name = "variants")]
    pub variants: Option<Vec<ProductVariant>>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

}


#[ComplexObject]
impl Product {

    #[graphql(name = "thumbnail")]
    async fn thumbnail(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<crate::account::GqlImage> {

        {
        use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
        let pid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let img: Option<(String, String)> = saleor_rustify_db::entities::product_productmedia::Entity::find()
            .select_only()
            .column(saleor_rustify_db::entities::product_productmedia::Column::Image)
            .column(saleor_rustify_db::entities::product_productmedia::Column::Alt)
            .filter(saleor_rustify_db::entities::product_productmedia::Column::ProductId.eq(pid))
            .order_by_asc(saleor_rustify_db::entities::product_productmedia::Column::SortOrder)
            .into_tuple()
            .all(&db)
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(p, alt): (Option<String>, String)| p.map(|path| (path, alt)))
            .next();
        img.map(|(path, alt)| crate::account::GqlImage {
            url: crate::common::media_url(&path),
            alt: Some(alt),
        })
    }

    }

    #[graphql(name = "mediaById")]
    async fn media_by_id(&self, ctx: &Context<'_>, #[graphql(name = "id")] _arg_id: ID) -> Option<ProductMedia> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        crate::catalog::media_by_id(&db, &_arg_id.0).await.unwrap_or(None)
    }

    }

    #[graphql(name = "productVariants")]
    async fn product_variants(&self, ctx: &Context<'_>, #[graphql(name = "filter")] _arg_filter: Option<ProductVariantFilterInput>, #[graphql(name = "where")] _arg_where: Option<ProductVariantWhereInput>, #[graphql(name = "sortBy")] _arg_sort_by: Option<ProductVariantSortingInput>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ProductVariantCountableConnection> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let pid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let search = _arg_filter.as_ref().and_then(|f| f.search.clone());
        crate::catalog::product_variants_page(&db, pid, search, _arg_first.clone(), _arg_after.clone()).await.unwrap_or(None)
    }

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ProductTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::product_translation(&db, eid, lang).await
    }

    }

    #[graphql(name = "pricing")]
    async fn pricing(&self, ctx: &Context<'_>, #[graphql(name = "address")] _arg_address: Option<AddressInput>) -> Option<ProductPricingInfo> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::product_pricing_info(&db, &gid, crate::catalog::request_channel(ctx).as_deref()).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductAttributeAssign")]
pub struct ProductAttributeAssign {

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductAttributeAssignmentUpdate")]
pub struct ProductAttributeAssignmentUpdate {

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductAttributeUnassign")]
pub struct ProductAttributeUnassign {

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductBulkDelete")]
pub struct ProductBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductChannelListing", complex)]
pub struct ProductChannelListing {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "publishedAt")]
    pub published_at: Option<DateTime<Utc>>,

    #[graphql(name = "isPublished")]
    pub is_published: Option<bool>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "visibleInListings")]
    pub visible_in_listings: Option<bool>,

    #[graphql(name = "availableForPurchaseAt")]
    pub available_for_purchase_at: Option<DateTime<Utc>>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

    #[graphql(name = "pricing")]
    pub pricing: Option<ProductPricingInfo>,

}


#[ComplexObject]
impl ProductChannelListing {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductChannelListingError")]
pub struct ProductChannelListingError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductChannelListingUpdate")]
pub struct ProductChannelListingUpdate {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductChannelListingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductCountableEdge")]
pub struct ProductCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Product>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductCreate")]
pub struct ProductCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "product")]
    pub product: Option<Product>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductDelete")]
pub struct ProductDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductError")]
pub struct ProductError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMedia", complex)]
pub struct ProductMedia {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "sortOrder")]
    pub sort_order: Option<i32>,

    #[graphql(name = "alt")]
    pub alt: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "oembedData")]
    pub oembed_data: Option<GenJSONString>,

}


#[ComplexObject]
impl ProductMedia {

    #[graphql(name = "url")]
    async fn url(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<String> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let mid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        use sea_orm::{EntityTrait, QuerySelect};
        let path: Option<String> = saleor_rustify_db::entities::product_productmedia::Entity::find_by_id(mid)
            .select_only().column(saleor_rustify_db::entities::product_productmedia::Column::Image)
            .into_tuple::<Option<String>>().one(&db).await.unwrap_or(None).flatten();
        path.map(|pp| crate::common::media_url(&pp))
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMediaBulkDelete")]
pub struct ProductMediaBulkDelete {

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMediaCreate")]
pub struct ProductMediaCreate {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "media")]
    pub media: Option<ProductMedia>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMediaDelete")]
pub struct ProductMediaDelete {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMediaReorder")]
pub struct ProductMediaReorder {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductMediaUpdate")]
pub struct ProductMediaUpdate {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductPricingInfo")]
pub struct ProductPricingInfo {

    #[graphql(name = "priceRange")]
    pub price_range: Option<TaxedMoneyRange>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTranslatableContent", complex)]
pub struct ProductTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "attributeValues")]
    pub attribute_values: Vec<AttributeValueTranslatableContent>,

}


#[ComplexObject]
impl ProductTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ProductTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.product.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::product_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTranslate")]
pub struct ProductTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "product")]
    pub product: Option<Product>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTranslation")]
pub struct ProductTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "seoTitle")]
    pub seo_title: Option<String>,

    #[graphql(name = "seoDescription")]
    pub seo_description: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductType", complex)]
pub struct ProductType {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "hasVariants")]
    pub has_variants: Option<bool>,

    #[graphql(name = "isShippingRequired")]
    pub is_shipping_required: Option<bool>,

    #[graphql(name = "weight")]
    pub weight: Option<Weight>,

    #[graphql(name = "kind")]
    pub kind: Option<String>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

    #[graphql(name = "assignedVariantAttributes")]
    pub assigned_variant_attributes: Vec<AssignedVariantAttribute>,

    #[graphql(name = "productAttributes")]
    pub product_attributes: Vec<Attribute>,

}


#[ComplexObject]
impl ProductType {

    #[graphql(name = "variantAttributes")]
    async fn variant_attributes(&self, #[graphql(name = "variantSelection")] _arg_variant_selection: Option<VariantAttributeScope>) -> Vec<Attribute> {

        vec![]

    }

    #[graphql(name = "availableAttributes")]
    async fn available_attributes(&self, #[graphql(name = "filter")] _arg_filter: Option<AttributeFilterInput>, #[graphql(name = "where")] _arg_where: Option<AttributeWhereInput>, #[graphql(name = "search")] _arg_search: Option<String>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<Box<AttributeCountableConnection>> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeBulkDelete")]
pub struct ProductTypeBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeCountableConnection")]
pub struct ProductTypeCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<ProductTypeCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeCountableEdge")]
pub struct ProductTypeCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Box<ProductType>>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeCreate")]
pub struct ProductTypeCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeDelete")]
pub struct ProductTypeDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeReorderAttributes")]
pub struct ProductTypeReorderAttributes {

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductTypeUpdate")]
pub struct ProductTypeUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "productType")]
    pub product_type: Option<ProductType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductUpdate")]
pub struct ProductUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariant", complex)]
pub struct ProductVariant {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "sku")]
    pub sku: Option<String>,

    #[graphql(name = "product")]
    pub product: Option<Box<Product>>,

    #[graphql(name = "trackInventory")]
    pub track_inventory: Option<bool>,

    #[graphql(name = "quantityLimitPerCustomer")]
    pub quantity_limit_per_customer: Option<i32>,

    #[graphql(name = "weight")]
    pub weight: Option<Weight>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<ProductVariantChannelListing>,

    #[graphql(name = "media")]
    pub media: Vec<ProductMedia>,

    #[graphql(name = "stocks")]
    pub stocks: Vec<Stock>,

    #[graphql(name = "quantityAvailable")]
    pub quantity_available: Option<i32>,

    #[graphql(name = "updatedAt")]
    pub updated_at: Option<DateTime<Utc>>,

}


#[ComplexObject]
impl ProductVariant {

    #[graphql(name = "pricing")]
    async fn pricing(&self, ctx: &Context<'_>, #[graphql(name = "address")] _arg_address: Option<AddressInput>) -> Option<VariantPricingInfo> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::variant_pricing_info(&db, &gid, crate::catalog::request_channel(ctx).as_deref()).await
    }

    }

    #[graphql(name = "attributes")]
    async fn attributes(&self, ctx: &Context<'_>, #[graphql(name = "variantSelection")] _arg_variant_selection: Option<VariantAttributeScope>) -> Vec<SelectedAttribute> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return vec![],
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::catalog::variant_attributes(&db, &gid).await
    }

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ProductVariantTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::product_variant_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantBulkCreate")]
pub struct ProductVariantBulkCreate {

    #[graphql(name = "productVariants")]
    pub product_variants: Vec<ProductVariant>,

    #[graphql(name = "results")]
    pub results: Vec<ProductVariantBulkResult>,

    #[graphql(name = "errors")]
    pub errors: Vec<BulkProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantBulkDelete")]
pub struct ProductVariantBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantBulkError")]
pub struct ProductVariantBulkError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "attributes")]
    pub attributes: Vec<ID>,

    #[graphql(name = "values")]
    pub values: Vec<ID>,

    #[graphql(name = "warehouses")]
    pub warehouses: Vec<ID>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantBulkResult")]
pub struct ProductVariantBulkResult {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductVariantBulkError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantBulkUpdate")]
pub struct ProductVariantBulkUpdate {

    #[graphql(name = "results")]
    pub results: Vec<ProductVariantBulkResult>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductVariantBulkError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantChannelListing", complex)]
pub struct ProductVariantChannelListing {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "price")]
    pub price: Option<crate::common::Money>,

    #[graphql(name = "costPrice")]
    pub cost_price: Option<crate::common::Money>,

    #[graphql(name = "priorPrice")]
    pub prior_price: Option<crate::common::Money>,

    #[graphql(name = "isAvailableForPurchase")]
    pub is_available_for_purchase: Option<bool>,

}


#[ComplexObject]
impl ProductVariantChannelListing {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantChannelListingUpdate")]
pub struct ProductVariantChannelListingUpdate {

    #[graphql(name = "variant")]
    pub variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductChannelListingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantCountableConnection")]
pub struct ProductVariantCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<ProductVariantCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantCountableEdge")]
pub struct ProductVariantCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<ProductVariant>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantCreate")]
pub struct ProductVariantCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantDelete")]
pub struct ProductVariantDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantReorder")]
pub struct ProductVariantReorder {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantSetDefault")]
pub struct ProductVariantSetDefault {

    #[graphql(name = "product")]
    pub product: Option<Product>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantStocksCreate")]
pub struct ProductVariantStocksCreate {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<BulkStockError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantStocksDelete")]
pub struct ProductVariantStocksDelete {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<StockError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantStocksUpdate")]
pub struct ProductVariantStocksUpdate {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<BulkStockError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantTranslatableContent", complex)]
pub struct ProductVariantTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "attributeValues")]
    pub attribute_values: Vec<AttributeValueTranslatableContent>,

}


#[ComplexObject]
impl ProductVariantTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ProductVariantTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.product_variant.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::product_variant_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantTranslate")]
pub struct ProductVariantTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantTranslation")]
pub struct ProductVariantTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ProductVariantUpdate")]
pub struct ProductVariantUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Promotion", complex)]
pub struct Promotion {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "rules")]
    pub rules: Vec<PromotionRule>,

}


#[ComplexObject]
impl Promotion {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionCountableConnection")]
pub struct PromotionCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<PromotionCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionCountableEdge")]
pub struct PromotionCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Promotion>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionCreate")]
pub struct PromotionCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionCreateError>,

    #[graphql(name = "promotion")]
    pub promotion: Option<Promotion>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionCreateError")]
pub struct PromotionCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "index")]
    pub index: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionDelete")]
pub struct PromotionDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionDeleteError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionDeleteError")]
pub struct PromotionDeleteError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRule", complex)]
pub struct PromotionRule {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<serde_json::Value>,

    #[graphql(name = "channels")]
    pub channels: Vec<Channel>,

    #[graphql(name = "rewardValue")]
    pub reward_value: Option<GenPositiveDecimal>,

    #[graphql(name = "rewardValueType")]
    pub reward_value_type: Option<String>,

    #[graphql(name = "cataloguePredicate")]
    pub catalogue_predicate: Option<serde_json::Value>,

    #[graphql(name = "orderPredicate")]
    pub order_predicate: Option<serde_json::Value>,

    #[graphql(name = "rewardType")]
    pub reward_type: Option<String>,

    #[graphql(name = "giftIds")]
    pub gift_ids: Vec<ID>,

}


#[ComplexObject]
impl PromotionRule {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleCreate")]
pub struct PromotionRuleCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionRuleCreateError>,

    #[graphql(name = "promotionRule")]
    pub promotion_rule: Option<PromotionRule>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleCreateError")]
pub struct PromotionRuleCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleDelete")]
pub struct PromotionRuleDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionRuleDeleteError>,

    #[graphql(name = "promotionRule")]
    pub promotion_rule: Option<PromotionRule>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleDeleteError")]
pub struct PromotionRuleDeleteError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleUpdate")]
pub struct PromotionRuleUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionRuleUpdateError>,

    #[graphql(name = "promotionRule")]
    pub promotion_rule: Option<PromotionRule>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionRuleUpdateError")]
pub struct PromotionRuleUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionUpdate")]
pub struct PromotionUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<PromotionUpdateError>,

    #[graphql(name = "promotion")]
    pub promotion: Option<Promotion>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "PromotionUpdateError")]
pub struct PromotionUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefreshToken")]
pub struct RefreshToken {

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefundReasonReferenceTypeClear")]
pub struct RefundReasonReferenceTypeClear {

    #[graphql(name = "errors")]
    pub errors: Vec<RefundReasonReferenceTypeClearError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefundReasonReferenceTypeClearError")]
pub struct RefundReasonReferenceTypeClearError {

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefundSettings")]
pub struct RefundSettings {

    #[graphql(name = "reasonReferenceType")]
    pub reason_reference_type: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefundSettingsUpdate")]
pub struct RefundSettingsUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<RefundSettingsUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RefundSettingsUpdateError")]
pub struct RefundSettingsUpdateError {

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "RequestPasswordReset")]
pub struct RequestPasswordReset {

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ReturnReasonReferenceTypeClear")]
pub struct ReturnReasonReferenceTypeClear {

    #[graphql(name = "errors")]
    pub errors: Vec<ReturnReasonReferenceTypeClearError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ReturnReasonReferenceTypeClearError")]
pub struct ReturnReasonReferenceTypeClearError {

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ReturnSettings")]
pub struct ReturnSettings {

    #[graphql(name = "reasonReferenceType")]
    pub reason_reference_type: Option<PageType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ReturnSettingsUpdate")]
pub struct ReturnSettingsUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ReturnSettingsUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ReturnSettingsUpdateError")]
pub struct ReturnSettingsUpdateError {

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Sale", complex)]
pub struct Sale {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<SaleChannelListing>,

}


#[ComplexObject]
impl Sale {

    #[graphql(name = "categories")]
    async fn categories(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CategoryCountableConnection> {

        None

    }

    #[graphql(name = "collections")]
    async fn collections(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CollectionCountableConnection> {

        None

    }

    #[graphql(name = "products")]
    async fn products(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::catalog::GqlProductConnection> {

        None

    }

    #[graphql(name = "variants")]
    async fn variants(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ProductVariantCountableConnection> {

        None

    }

    #[graphql(name = "translation")]
    async fn translation(&self, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<SaleTranslation> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleChannelListing")]
pub struct SaleChannelListing {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "discountValue")]
    pub discount_value: Option<f64>,

    #[graphql(name = "currency")]
    pub currency: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleCountableConnection")]
pub struct SaleCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<SaleCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleCountableEdge")]
pub struct SaleCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Sale>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleTranslatableContent", complex)]
pub struct SaleTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "sale")]
    pub sale: Option<Sale>,

}


#[ComplexObject]
impl SaleTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<SaleTranslation> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleTranslate")]
pub struct SaleTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "sale")]
    pub sale: Option<Sale>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SaleTranslation")]
pub struct SaleTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SelectedAttribute")]
pub struct SelectedAttribute {

    #[graphql(name = "attribute")]
    pub attribute: Option<Attribute>,

    #[graphql(name = "values")]
    pub values: Vec<AttributeValue>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "SetPassword")]
pub struct SetPassword {

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "refreshToken")]
    pub refresh_token: Option<String>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingError")]
pub struct ShippingError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "channels")]
    pub channels: Vec<ID>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethod", complex)]
pub struct ShippingMethod {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "price")]
    pub price: Option<crate::common::Money>,

    #[graphql(name = "active")]
    pub active: Option<bool>,

    #[graphql(name = "message")]
    pub message: Option<String>,

}


#[ComplexObject]
impl ShippingMethod {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ShippingMethodTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::shipping_method_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodChannelListing")]
pub struct ShippingMethodChannelListing {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "channel")]
    pub channel: Option<Box<Channel>>,

    #[graphql(name = "maximumOrderPrice")]
    pub maximum_order_price: Option<crate::common::Money>,

    #[graphql(name = "minimumOrderPrice")]
    pub minimum_order_price: Option<crate::common::Money>,

    #[graphql(name = "price")]
    pub price: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodChannelListingUpdate")]
pub struct ShippingMethodChannelListingUpdate {

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethodType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodPostalCodeRule")]
pub struct ShippingMethodPostalCodeRule {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "start")]
    pub start: Option<String>,

    #[graphql(name = "end")]
    pub end: Option<String>,

    #[graphql(name = "inclusionType")]
    pub inclusion_type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodTranslatableContent", complex)]
pub struct ShippingMethodTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "shippingMethodId")]
    pub shipping_method_id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethodType>,

}


#[ComplexObject]
impl ShippingMethodTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ShippingMethodTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.shipping_method.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::shipping_method_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodTranslation")]
pub struct ShippingMethodTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingMethodType", complex)]
pub struct ShippingMethodType {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<GenJSONString>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<ShippingMethodChannelListing>,

    #[graphql(name = "postalCodeRules")]
    pub postal_code_rules: Vec<ShippingMethodPostalCodeRule>,

    #[graphql(name = "minimumOrderWeight")]
    pub minimum_order_weight: Option<Weight>,

    #[graphql(name = "maximumOrderWeight")]
    pub maximum_order_weight: Option<Weight>,

    #[graphql(name = "maximumDeliveryDays")]
    pub maximum_delivery_days: Option<i32>,

    #[graphql(name = "minimumDeliveryDays")]
    pub minimum_delivery_days: Option<i32>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

}


#[ComplexObject]
impl ShippingMethodType {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<ShippingMethodTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::shipping_method_translation(&db, eid, lang).await
    }

    }

    #[graphql(name = "excludedProducts")]
    async fn excluded_products(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::catalog::GqlProductConnection> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceCreate")]
pub struct ShippingPriceCreate {

    #[graphql(name = "shippingZone")]
    pub shipping_zone: Option<ShippingZone>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethodType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceDelete")]
pub struct ShippingPriceDelete {

    #[graphql(name = "shippingZone")]
    pub shipping_zone: Option<ShippingZone>,

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceExcludeProducts")]
pub struct ShippingPriceExcludeProducts {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceRemoveProductFromExclude")]
pub struct ShippingPriceRemoveProductFromExclude {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceTranslate")]
pub struct ShippingPriceTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethodType>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingPriceUpdate")]
pub struct ShippingPriceUpdate {

    #[graphql(name = "shippingMethod")]
    pub shipping_method: Option<ShippingMethodType>,

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZone", complex)]
pub struct ShippingZone {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "default")]
    pub default: Option<bool>,

    #[graphql(name = "priceRange")]
    pub price_range: Option<MoneyRange>,

    #[graphql(name = "countries")]
    pub countries: Vec<crate::common::GqlCountryDisplay>,

    #[graphql(name = "shippingMethods")]
    pub shipping_methods: Vec<ShippingMethodType>,

    #[graphql(name = "warehouses")]
    pub warehouses: Vec<Box<Warehouse>>,

    #[graphql(name = "channels")]
    pub channels: Vec<Box<Channel>>,

    #[graphql(name = "description")]
    pub description: Option<String>,

}


#[ComplexObject]
impl ShippingZone {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneBulkDelete")]
pub struct ShippingZoneBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneCountableConnection")]
pub struct ShippingZoneCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<ShippingZoneCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneCountableEdge")]
pub struct ShippingZoneCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<ShippingZone>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneCreate")]
pub struct ShippingZoneCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

    #[graphql(name = "shippingZone")]
    pub shipping_zone: Option<ShippingZone>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneDelete")]
pub struct ShippingZoneDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShippingZoneUpdate")]
pub struct ShippingZoneUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<ShippingError>,

    #[graphql(name = "shippingZone")]
    pub shipping_zone: Option<ShippingZone>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Shop", complex)]
pub struct Shop {

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "availablePaymentGateways")]
    pub available_payment_gateways: Vec<PaymentGateway>,

    #[graphql(name = "availableExternalAuthentications")]
    pub available_external_authentications: Vec<ExternalAuthentication>,

    #[graphql(name = "channelCurrencies")]
    pub channel_currencies: Vec<String>,

    #[graphql(name = "defaultCountry")]
    pub default_country: Option<crate::common::GqlCountryDisplay>,

    #[graphql(name = "defaultMailSenderName")]
    pub default_mail_sender_name: Option<String>,

    #[graphql(name = "defaultMailSenderAddress")]
    pub default_mail_sender_address: Option<String>,

    #[graphql(name = "description")]
    pub description: Option<String>,

    #[graphql(name = "domain")]
    pub domain: Option<Domain>,

    #[graphql(name = "languages")]
    pub languages: Vec<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "permissions")]
    pub permissions: Vec<crate::commerce::GqlPermission>,

    #[graphql(name = "fulfillmentAutoApprove")]
    pub fulfillment_auto_approve: Option<bool>,

    #[graphql(name = "fulfillmentAllowUnpaid")]
    pub fulfillment_allow_unpaid: Option<bool>,

    #[graphql(name = "allowStorefrontTraffic")]
    pub allow_storefront_traffic: Option<bool>,

    #[graphql(name = "defaultWeightUnit")]
    pub default_weight_unit: Option<String>,

    #[graphql(name = "reserveStockDurationAnonymousUser")]
    pub reserve_stock_duration_anonymous_user: Option<i32>,

    #[graphql(name = "reserveStockDurationAuthenticatedUser")]
    pub reserve_stock_duration_authenticated_user: Option<i32>,

    #[graphql(name = "limitQuantityPerCheckout")]
    pub limit_quantity_per_checkout: Option<i32>,

    #[graphql(name = "companyAddress")]
    pub company_address: Option<crate::order::GqlAddress>,

    #[graphql(name = "customerSetPasswordUrl")]
    pub customer_set_password_url: Option<String>,

    #[graphql(name = "staffNotificationRecipients")]
    pub staff_notification_recipients: Vec<StaffNotificationRecipient>,

    #[graphql(name = "enableAccountConfirmationByEmail")]
    pub enable_account_confirmation_by_email: Option<bool>,

    #[graphql(name = "limits")]
    pub limits: Option<crate::commerce::GqlLimitInfo>,

    #[graphql(name = "announcements")]
    pub announcements: Vec<crate::commerce::GqlAnnouncement>,

    #[graphql(name = "version")]
    pub version: Option<String>,

    #[graphql(name = "availableTaxApps")]
    pub available_tax_apps: Vec<App>,

    #[graphql(name = "preserveAllAddressFields")]
    pub preserve_all_address_fields: Option<bool>,

    #[graphql(name = "passwordLoginMode")]
    pub password_login_mode: Option<String>,

    #[graphql(name = "useLegacyShippingZoneStockAvailability")]
    pub use_legacy_shipping_zone_stock_availability: Option<bool>,

    #[graphql(name = "useLegacyUpdateWebhookEmission")]
    pub use_legacy_update_webhook_emission: Option<bool>,

}


#[ComplexObject]
impl Shop {

    #[graphql(name = "countries")]
    async fn countries(&self, #[graphql(name = "languageCode")] _arg_language_code: Option<LanguageCodeEnum>, #[graphql(name = "filter")] _arg_filter: Option<CountryFilterInput>) -> Vec<crate::common::GqlCountryDisplay> {

        vec![]

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShopAddressUpdate")]
pub struct ShopAddressUpdate {

    #[graphql(name = "shop")]
    pub shop: Option<Shop>,

    #[graphql(name = "errors")]
    pub errors: Vec<ShopError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "ShopError")]
pub struct ShopError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffCreate")]
pub struct StaffCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<StaffError>,

    #[graphql(name = "user")]
    pub user: Option<User>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffDelete")]
pub struct StaffDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<StaffError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffError")]
pub struct StaffError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffNotificationRecipient")]
pub struct StaffNotificationRecipient {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "active")]
    pub active: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffNotificationRecipientCreate")]
pub struct StaffNotificationRecipientCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<ShopError>,

    #[graphql(name = "staffNotificationRecipient")]
    pub staff_notification_recipient: Option<StaffNotificationRecipient>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffNotificationRecipientDelete")]
pub struct StaffNotificationRecipientDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<ShopError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StaffUpdate")]
pub struct StaffUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<StaffError>,

    #[graphql(name = "user")]
    pub user: Option<User>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Stock", complex)]
pub struct Stock {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

    #[graphql(name = "quantity")]
    pub quantity: Option<i32>,

    #[graphql(name = "quantityAllocated")]
    pub quantity_allocated: Option<i32>,

}


#[ComplexObject]
impl Stock {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "StockError")]
pub struct StockError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClass", complex)]
pub struct TaxClass {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "countries")]
    pub countries: Vec<TaxClassCountryRate>,

}


#[ComplexObject]
impl TaxClass {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassCountableConnection")]
pub struct TaxClassCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<TaxClassCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassCountableEdge")]
pub struct TaxClassCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<TaxClass>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassCountryRate")]
pub struct TaxClassCountryRate {

    #[graphql(name = "country")]
    pub country: Option<crate::common::GqlCountryDisplay>,

    #[graphql(name = "rate")]
    pub rate: Option<f64>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<Box<TaxClass>>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassCreate")]
pub struct TaxClassCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxClassCreateError>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassCreateError")]
pub struct TaxClassCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassDelete")]
pub struct TaxClassDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxClassDeleteError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassDeleteError")]
pub struct TaxClassDeleteError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassUpdate")]
pub struct TaxClassUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxClassUpdateError>,

    #[graphql(name = "taxClass")]
    pub tax_class: Option<TaxClass>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxClassUpdateError")]
pub struct TaxClassUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfiguration", complex)]
pub struct TaxConfiguration {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "channel")]
    pub channel: Option<Box<Channel>>,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "taxCalculationStrategy")]
    pub tax_calculation_strategy: Option<String>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "pricesEnteredWithTax")]
    pub prices_entered_with_tax: Option<bool>,

    #[graphql(name = "countries")]
    pub countries: Vec<TaxConfigurationPerCountry>,

    #[graphql(name = "taxAppId")]
    pub tax_app_id: Option<String>,

}


#[ComplexObject]
impl TaxConfiguration {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfigurationCountableConnection")]
pub struct TaxConfigurationCountableConnection {

    #[graphql(name = "edges")]
    pub edges: Vec<TaxConfigurationCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfigurationCountableEdge")]
pub struct TaxConfigurationCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<TaxConfiguration>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfigurationPerCountry")]
pub struct TaxConfigurationPerCountry {

    #[graphql(name = "country")]
    pub country: Option<crate::common::GqlCountryDisplay>,

    #[graphql(name = "chargeTaxes")]
    pub charge_taxes: Option<bool>,

    #[graphql(name = "taxCalculationStrategy")]
    pub tax_calculation_strategy: Option<String>,

    #[graphql(name = "displayGrossPrices")]
    pub display_gross_prices: Option<bool>,

    #[graphql(name = "taxAppId")]
    pub tax_app_id: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfigurationUpdate")]
pub struct TaxConfigurationUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxConfigurationUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxConfigurationUpdateError")]
pub struct TaxConfigurationUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxCountryConfiguration")]
pub struct TaxCountryConfiguration {

    #[graphql(name = "country")]
    pub country: Option<crate::common::GqlCountryDisplay>,

    #[graphql(name = "taxClassCountryRates")]
    pub tax_class_country_rates: Vec<TaxClassCountryRate>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxCountryConfigurationDelete")]
pub struct TaxCountryConfigurationDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxCountryConfigurationDeleteError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxCountryConfigurationDeleteError")]
pub struct TaxCountryConfigurationDeleteError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxCountryConfigurationUpdate")]
pub struct TaxCountryConfigurationUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<TaxCountryConfigurationUpdateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxCountryConfigurationUpdateError")]
pub struct TaxCountryConfigurationUpdateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TaxedMoneyRange")]
pub struct TaxedMoneyRange {

    #[graphql(name = "start")]
    pub start: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "stop")]
    pub stop: Option<crate::order::GqlTaxedMoney>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TimePeriod")]
pub struct TimePeriod {

    #[graphql(name = "amount")]
    pub amount: Option<i32>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Transaction")]
pub struct Transaction {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "created")]
    pub created: Option<DateTime<Utc>>,

    #[graphql(name = "token")]
    pub token: Option<String>,

    #[graphql(name = "kind")]
    pub kind: Option<String>,

    #[graphql(name = "isSuccess")]
    pub is_success: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionCreate")]
pub struct TransactionCreate {

    #[graphql(name = "transaction")]
    pub transaction: Option<TransactionItem>,

    #[graphql(name = "errors")]
    pub errors: Vec<TransactionCreateError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionCreateError")]
pub struct TransactionCreateError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionEvent", complex)]
pub struct TransactionEvent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "reasonReference")]
    pub reason_reference: Option<Page>,

    #[graphql(name = "externalUrl")]
    pub external_url: Option<String>,

    #[graphql(name = "amount")]
    pub amount: Option<crate::common::Money>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "createdBy")]
    pub created_by: Option<UserOrApp>,

}


#[ComplexObject]
impl TransactionEvent {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionItem", complex)]
pub struct TransactionItem {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "createdAt")]
    pub created_at: Option<DateTime<Utc>>,

    #[graphql(name = "actions")]
    pub actions: Vec<String>,

    #[graphql(name = "authorizedAmount")]
    pub authorized_amount: Option<crate::common::Money>,

    #[graphql(name = "authorizePendingAmount")]
    pub authorize_pending_amount: Option<crate::common::Money>,

    #[graphql(name = "refundedAmount")]
    pub refunded_amount: Option<crate::common::Money>,

    #[graphql(name = "refundPendingAmount")]
    pub refund_pending_amount: Option<crate::common::Money>,

    #[graphql(name = "canceledAmount")]
    pub canceled_amount: Option<crate::common::Money>,

    #[graphql(name = "cancelPendingAmount")]
    pub cancel_pending_amount: Option<crate::common::Money>,

    #[graphql(name = "chargedAmount")]
    pub charged_amount: Option<crate::common::Money>,

    #[graphql(name = "chargePendingAmount")]
    pub charge_pending_amount: Option<crate::common::Money>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "pspReference")]
    pub psp_reference: Option<String>,

    #[graphql(name = "events")]
    pub events: Vec<TransactionEvent>,

    #[graphql(name = "createdBy")]
    pub created_by: Option<UserOrApp>,

    #[graphql(name = "externalUrl")]
    pub external_url: Option<String>,

    #[graphql(name = "paymentMethodDetails")]
    pub payment_method_details: Option<PaymentMethodDetails>,

}


#[ComplexObject]
impl TransactionItem {

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionRequestAction")]
pub struct TransactionRequestAction {

    #[graphql(name = "transaction")]
    pub transaction: Option<TransactionItem>,

    #[graphql(name = "errors")]
    pub errors: Vec<TransactionRequestActionError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionRequestActionError")]
pub struct TransactionRequestActionError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionRequestRefundForGrantedRefund")]
pub struct TransactionRequestRefundForGrantedRefund {

    #[graphql(name = "transaction")]
    pub transaction: Option<TransactionItem>,

    #[graphql(name = "errors")]
    pub errors: Vec<TransactionRequestRefundForGrantedRefundError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TransactionRequestRefundForGrantedRefundError")]
pub struct TransactionRequestRefundForGrantedRefundError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TranslatableItemConnection")]
pub struct TranslatableItemConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<TranslatableItemEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TranslatableItemEdge")]
pub struct TranslatableItemEdge {

    #[graphql(name = "node")]
    pub node: Option<TranslatableItem>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "TranslationError")]
pub struct TranslationError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UpdateMetadata")]
pub struct UpdateMetadata {

    #[graphql(name = "errors")]
    pub errors: Vec<MetadataError>,

    #[graphql(name = "item")]
    pub item: Option<ObjectWithMetadata>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UpdatePrivateMetadata")]
pub struct UpdatePrivateMetadata {

    #[graphql(name = "errors")]
    pub errors: Vec<MetadataError>,

    #[graphql(name = "item")]
    pub item: Option<ObjectWithMetadata>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UploadError")]
pub struct UploadError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "User", complex)]
pub struct User {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "firstName")]
    pub first_name: Option<String>,

    #[graphql(name = "lastName")]
    pub last_name: Option<String>,

    #[graphql(name = "isStaff")]
    pub is_staff: Option<bool>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "isConfirmed")]
    pub is_confirmed: Option<bool>,

    #[graphql(name = "addresses")]
    pub addresses: Vec<crate::order::GqlAddress>,

    #[graphql(name = "note")]
    pub note: Option<String>,

    #[graphql(name = "userPermissions")]
    pub user_permissions: Vec<crate::account::GqlUserPermission>,

    #[graphql(name = "permissionGroups")]
    pub permission_groups: Vec<Group>,

    #[graphql(name = "editableGroups")]
    pub editable_groups: Vec<Group>,

    #[graphql(name = "accessibleChannels")]
    pub accessible_channels: Vec<Channel>,

    #[graphql(name = "restrictedAccessToChannels")]
    pub restricted_access_to_channels: Option<bool>,

    #[graphql(name = "defaultShippingAddress")]
    pub default_shipping_address: Option<crate::order::GqlAddress>,

    #[graphql(name = "defaultBillingAddress")]
    pub default_billing_address: Option<crate::order::GqlAddress>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "customerType")]
    pub customer_type: Option<CustomerType>,

    #[graphql(name = "lastLogin")]
    pub last_login: Option<DateTime<Utc>>,

    #[graphql(name = "dateJoined")]
    pub date_joined: Option<DateTime<Utc>>,

}


#[ComplexObject]
impl User {

    #[graphql(name = "assignedAttributes")]
    async fn assigned_attributes(&self, #[graphql(name = "limit")] _arg_limit: Option<i32>) -> Vec<AssignedAttribute> {

        vec![]

    }

    #[graphql(name = "giftCards")]
    async fn gift_cards(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<GiftCardCountableConnection> {

        None

    }

    #[graphql(name = "orders")]
    async fn orders(&self, ctx: &Context<'_>, #[graphql(name = "where")] _arg_where: Option<CustomerOrderWhereInput>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::order::GqlOrderConnection> {

        {
        use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QuerySelect};
        let uid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let n = saleor_rustify_db::entities::order_order::Entity::find()
            .select_only()
            .column(saleor_rustify_db::entities::order_order::Column::Id)
            .filter(saleor_rustify_db::entities::order_order::Column::UserId.eq(uid))
            .into_tuple::<uuid::Uuid>()
            .all(&db)
            .await
            .unwrap_or_default()
            .len();
        Some(crate::order::GqlOrderConnection {
            total_count: Some(n as i32),
            edges: vec![],
            page_info: crate::common::PageInfo {
                has_next_page: false,
                has_previous_page: false,
                start_cursor: None,
                end_cursor: None,
            },
        })
    }

    }

    #[graphql(name = "avatar")]
    async fn avatar(&self, ctx: &Context<'_>, #[graphql(name = "size")] _arg_size: Option<i32>, #[graphql(name = "format")] _arg_format: Option<ThumbnailFormatEnum>) -> Option<crate::account::GqlImage> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let gid = self.id.as_ref().map(|i| i.0.clone()).unwrap_or_default();
        crate::uploads::user_avatar(&db, &gid).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UserAvatarDelete")]
pub struct UserAvatarDelete {

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UserAvatarUpdate")]
pub struct UserAvatarUpdate {

    #[graphql(name = "user")]
    pub user: Option<User>,

    #[graphql(name = "errors")]
    pub errors: Vec<crate::account::GqlAccountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UserCountableConnection")]
pub struct UserCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<UserCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "UserCountableEdge")]
pub struct UserCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<User>,

    #[graphql(name = "cursor")]
    pub cursor: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VariantMediaAssign")]
pub struct VariantMediaAssign {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VariantMediaUnassign")]
pub struct VariantMediaUnassign {

    #[graphql(name = "productVariant")]
    pub product_variant: Option<ProductVariant>,

    #[graphql(name = "errors")]
    pub errors: Vec<ProductError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VariantPricingInfo")]
pub struct VariantPricingInfo {

    #[graphql(name = "onSale")]
    pub on_sale: Option<bool>,

    #[graphql(name = "price")]
    pub price: Option<crate::order::GqlTaxedMoney>,

    #[graphql(name = "priceUndiscounted")]
    pub price_undiscounted: Option<crate::order::GqlTaxedMoney>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Voucher", complex)]
pub struct Voucher {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "externalReference")]
    pub external_reference: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "usageLimit")]
    pub usage_limit: Option<i32>,

    #[graphql(name = "used")]
    pub used: Option<i32>,

    #[graphql(name = "startDate")]
    pub start_date: Option<DateTime<Utc>>,

    #[graphql(name = "endDate")]
    pub end_date: Option<DateTime<Utc>>,

    #[graphql(name = "applyOncePerOrder")]
    pub apply_once_per_order: Option<bool>,

    #[graphql(name = "applyOncePerCustomer")]
    pub apply_once_per_customer: Option<bool>,

    #[graphql(name = "singleUse")]
    pub single_use: Option<bool>,

    #[graphql(name = "onlyForStaff")]
    pub only_for_staff: Option<bool>,

    #[graphql(name = "minCheckoutItemsQuantity")]
    pub min_checkout_items_quantity: Option<i32>,

    #[graphql(name = "countries")]
    pub countries: Vec<crate::common::GqlCountryDisplay>,

    #[graphql(name = "discountValueType")]
    pub discount_value_type: Option<String>,

    #[graphql(name = "type")]
    pub r#type: Option<String>,

    #[graphql(name = "channelListings")]
    pub channel_listings: Vec<VoucherChannelListing>,

}


#[ComplexObject]
impl Voucher {

    #[graphql(name = "codes")]
    async fn codes(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<VoucherCodeCountableConnection> {

        None

    }

    #[graphql(name = "categories")]
    async fn categories(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CategoryCountableConnection> {

        None

    }

    #[graphql(name = "collections")]
    async fn collections(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<CollectionCountableConnection> {

        None

    }

    #[graphql(name = "products")]
    async fn products(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::catalog::GqlProductConnection> {

        None

    }

    #[graphql(name = "variants")]
    async fn variants(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ProductVariantCountableConnection> {

        None

    }

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<VoucherTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.id.as_ref().and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::voucher_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherAddCatalogues")]
pub struct VoucherAddCatalogues {

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherBulkDelete")]
pub struct VoucherBulkDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherChannelListing")]
pub struct VoucherChannelListing {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "channel")]
    pub channel: Option<Channel>,

    #[graphql(name = "discountValue")]
    pub discount_value: Option<f64>,

    #[graphql(name = "currency")]
    pub currency: Option<String>,

    #[graphql(name = "minSpent")]
    pub min_spent: Option<crate::common::Money>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherChannelListingUpdate")]
pub struct VoucherChannelListingUpdate {

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCode")]
pub struct VoucherCode {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "code")]
    pub code: Option<String>,

    #[graphql(name = "used")]
    pub used: Option<i32>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCodeBulkDelete")]
pub struct VoucherCodeBulkDelete {

    #[graphql(name = "count")]
    pub count: Option<i32>,

    #[graphql(name = "errors")]
    pub errors: Vec<VoucherCodeBulkDeleteError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCodeBulkDeleteError")]
pub struct VoucherCodeBulkDeleteError {

    #[graphql(name = "path")]
    pub path: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCodeCountableConnection")]
pub struct VoucherCodeCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<VoucherCodeCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCodeCountableEdge")]
pub struct VoucherCodeCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<VoucherCode>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCountableConnection")]
pub struct VoucherCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<VoucherCountableEdge>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCountableEdge")]
pub struct VoucherCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Voucher>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherCreate")]
pub struct VoucherCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherDelete")]
pub struct VoucherDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherRemoveCatalogues")]
pub struct VoucherRemoveCatalogues {

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherTranslatableContent", complex)]
pub struct VoucherTranslatableContent {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

}


#[ComplexObject]
impl VoucherTranslatableContent {

    #[graphql(name = "translation")]
    async fn translation(&self, ctx: &Context<'_>, #[graphql(name = "languageCode")] _arg_language_code: LanguageCodeEnum) -> Option<VoucherTranslation> {

        {
        let db = match ctx.data_opt::<crate::context::GqlContext>().and_then(|g| g.db().ok()) {
            Some(d) => d.clone(),
            None => return None,
        };
        let eid: i32 = self.voucher.as_ref().and_then(|e| e.id.as_ref()).and_then(|i| saleor_rustify_db::catalog::parse_gid(&i.0)).unwrap_or(-1);
        let lang = crate::gen::language_code_value(&_arg_language_code);
        crate::translations::voucher_translation(&db, eid, lang).await
    }

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherTranslate")]
pub struct VoucherTranslate {

    #[graphql(name = "errors")]
    pub errors: Vec<TranslationError>,

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherTranslation")]
pub struct VoucherTranslation {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "language")]
    pub language: Option<crate::commerce::GqlLanguageDisplay>,

    #[graphql(name = "name")]
    pub name: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "VoucherUpdate")]
pub struct VoucherUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<DiscountError>,

    #[graphql(name = "voucher")]
    pub voucher: Option<Voucher>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Warehouse", complex)]
pub struct Warehouse {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "privateMetadata")]
    pub private_metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "metadata")]
    pub metadata: Vec<crate::common::MetadataItem>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "slug")]
    pub slug: Option<String>,

    #[graphql(name = "email")]
    pub email: Option<String>,

    #[graphql(name = "isPrivate")]
    pub is_private: Option<bool>,

    #[graphql(name = "address")]
    pub address: Option<crate::order::GqlAddress>,

    #[graphql(name = "clickAndCollectOption")]
    pub click_and_collect_option: Option<String>,

}


#[ComplexObject]
impl Warehouse {

    #[graphql(name = "shippingZones")]
    async fn shipping_zones(&self, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<ShippingZoneCountableConnection> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

    pub async fn gen_iface_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.metadata.clone()

    }

    pub async fn gen_iface_private_metadata(&self) -> Vec<crate::common::MetadataItem> {

        self.private_metadata.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseCountableConnection")]
pub struct WarehouseCountableConnection {

    #[graphql(name = "pageInfo")]
    pub page_info: Option<crate::common::PageInfo>,

    #[graphql(name = "edges")]
    pub edges: Vec<WarehouseCountableEdge>,

    #[graphql(name = "totalCount")]
    pub total_count: Option<i32>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseCountableEdge")]
pub struct WarehouseCountableEdge {

    #[graphql(name = "node")]
    pub node: Option<Warehouse>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseCreate")]
pub struct WarehouseCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<WarehouseError>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseDelete")]
pub struct WarehouseDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<WarehouseError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseError")]
pub struct WarehouseError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WarehouseUpdate")]
pub struct WarehouseUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<WarehouseError>,

    #[graphql(name = "warehouse")]
    pub warehouse: Option<Warehouse>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Webhook", complex)]
pub struct Webhook {

    #[graphql(name = "id")]
    pub id: Option<ID>,

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "syncEvents")]
    pub sync_events: Vec<WebhookEventSync>,

    #[graphql(name = "asyncEvents")]
    pub async_events: Vec<WebhookEventAsync>,

    #[graphql(name = "app")]
    pub app: Option<Box<App>>,

    #[graphql(name = "targetUrl")]
    pub target_url: Option<String>,

    #[graphql(name = "isActive")]
    pub is_active: Option<bool>,

    #[graphql(name = "secretKey")]
    pub secret_key: Option<String>,

    #[graphql(name = "subscriptionQuery")]
    pub subscription_query: Option<String>,

    #[graphql(name = "customHeaders")]
    pub custom_headers: Option<GenJSONString>,

    #[graphql(name = "payloadGeneration")]
    pub payload_generation: Option<WebhookPayloadGenerationEnum>,

}


#[ComplexObject]
impl Webhook {

    #[graphql(name = "eventDeliveries")]
    async fn event_deliveries(&self, #[graphql(name = "sortBy")] _arg_sort_by: Option<EventDeliverySortingInput>, #[graphql(name = "filter")] _arg_filter: Option<EventDeliveryFilterInput>, #[graphql(name = "before")] _arg_before: Option<String>, #[graphql(name = "after")] _arg_after: Option<String>, #[graphql(name = "first")] _arg_first: Option<i32>, #[graphql(name = "last")] _arg_last: Option<i32>) -> Option<crate::apps::GqlEventDeliveryConnection> {

        None

    }

    pub async fn gen_iface_id(&self) -> Option<ID> {

        self.id.clone()

    }

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookCreate")]
pub struct WebhookCreate {

    #[graphql(name = "errors")]
    pub errors: Vec<WebhookError>,

    #[graphql(name = "webhook")]
    pub webhook: Option<Webhook>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookDelete")]
pub struct WebhookDelete {

    #[graphql(name = "errors")]
    pub errors: Vec<WebhookError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookDryRun")]
pub struct WebhookDryRun {

    #[graphql(name = "payload")]
    pub payload: Option<GenJSONString>,

    #[graphql(name = "errors")]
    pub errors: Vec<WebhookDryRunError>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookDryRunError")]
pub struct WebhookDryRunError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookError")]
pub struct WebhookError {

    #[graphql(name = "field")]
    pub field: Option<String>,

    #[graphql(name = "message")]
    pub message: Option<String>,

    #[graphql(name = "code")]
    pub code: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookEventAsync")]
pub struct WebhookEventAsync {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "eventType")]
    pub event_type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookEventSync")]
pub struct WebhookEventSync {

    #[graphql(name = "name")]
    pub name: Option<String>,

    #[graphql(name = "eventType")]
    pub event_type: Option<String>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "WebhookUpdate")]
pub struct WebhookUpdate {

    #[graphql(name = "errors")]
    pub errors: Vec<WebhookError>,

    #[graphql(name = "webhook")]
    pub webhook: Option<Webhook>,

}


#[derive(SimpleObject, Clone)]
#[graphql(name = "Weight")]
pub struct Weight {

    #[graphql(name = "unit")]
    pub unit: Option<String>,

    #[graphql(name = "value")]
    pub value: Option<f64>,

}


#[derive(Union, Clone)]
#[graphql(name = "DeliveryMethod")]
pub enum DeliveryMethod {

    ShippingMethod(ShippingMethod),

    Warehouse(Warehouse),

}


#[derive(Union, Clone)]
#[graphql(name = "IssuingPrincipal")]
pub enum IssuingPrincipal {

    App(App),

    User(User),

}


#[derive(Union, Clone)]
#[graphql(name = "OrderOrCheckout")]
pub enum OrderOrCheckout {

    Checkout(Checkout),

    Order(Order),

}


#[derive(Union, Clone)]
#[graphql(name = "ReferenceType")]
pub enum ReferenceType {

    PageType(PageType),

    ProductType(ProductType),

}


#[derive(Union, Clone)]
#[graphql(name = "TaxSourceLine")]
pub enum TaxSourceLine {

    OrderLine(OrderLine),

}


#[derive(Union, Clone)]
#[graphql(name = "TaxSourceObject")]
pub enum TaxSourceObject {

    Checkout(Checkout),

    Order(Order),

}


#[derive(Union, Clone)]
#[graphql(name = "TranslatableItem")]
pub enum TranslatableItem {

    AttributeTranslatableContent(AttributeTranslatableContent),

    AttributeValueTranslatableContent(AttributeValueTranslatableContent),

    CategoryTranslatableContent(CategoryTranslatableContent),

    CollectionTranslatableContent(CollectionTranslatableContent),

    MenuItemTranslatableContent(MenuItemTranslatableContent),

    PageTranslatableContent(PageTranslatableContent),

    ProductTranslatableContent(ProductTranslatableContent),

    ProductVariantTranslatableContent(ProductVariantTranslatableContent),

    SaleTranslatableContent(SaleTranslatableContent),

    ShippingMethodTranslatableContent(ShippingMethodTranslatableContent),

    VoucherTranslatableContent(VoucherTranslatableContent),

}


#[derive(Union, Clone)]
#[graphql(name = "UserOrApp")]
pub enum UserOrApp {

    App(App),

    User(User),

}


#[derive(Interface, Clone)]
#[graphql(field(name = "attribute", method = "gen_iface_attribute", ty = "Option<Attribute>"))]
#[graphql(name = "AssignedAttribute")]
pub enum AssignedAttribute {

    AssignedBooleanAttribute(AssignedBooleanAttribute),

    AssignedDateAttribute(AssignedDateAttribute),

    AssignedDateTimeAttribute(AssignedDateTimeAttribute),

    AssignedFileAttribute(AssignedFileAttribute),

    AssignedMultiCategoryReferenceAttribute(AssignedMultiCategoryReferenceAttribute),

    AssignedMultiChoiceAttribute(AssignedMultiChoiceAttribute),

    AssignedMultiCollectionReferenceAttribute(AssignedMultiCollectionReferenceAttribute),

    AssignedMultiPageReferenceAttribute(AssignedMultiPageReferenceAttribute),

    AssignedMultiProductReferenceAttribute(AssignedMultiProductReferenceAttribute),

    AssignedMultiProductVariantReferenceAttribute(AssignedMultiProductVariantReferenceAttribute),

    AssignedNumericAttribute(AssignedNumericAttribute),

    AssignedPlainTextAttribute(AssignedPlainTextAttribute),

    AssignedSingleCategoryReferenceAttribute(AssignedSingleCategoryReferenceAttribute),

    AssignedSingleChoiceAttribute(AssignedSingleChoiceAttribute),

    AssignedSingleCollectionReferenceAttribute(AssignedSingleCollectionReferenceAttribute),

    AssignedSinglePageReferenceAttribute(AssignedSinglePageReferenceAttribute),

    AssignedSingleProductReferenceAttribute(AssignedSingleProductReferenceAttribute),

    AssignedSingleProductVariantReferenceAttribute(AssignedSingleProductVariantReferenceAttribute),

    AssignedSwatchAttribute(AssignedSwatchAttribute),

    AssignedTextAttribute(AssignedTextAttribute),

}


#[derive(Interface, Clone)]
#[graphql(field(name = "id", method = "gen_iface_id", ty = "Option<ID>"))]
#[graphql(name = "Node")]
pub enum Node {

    Address(crate::order::GqlAddress),

    App(App),

    AppInstallation(AppInstallation),

    Attribute(Attribute),

    AttributeTranslatableContent(AttributeTranslatableContent),

    AttributeValue(AttributeValue),

    AttributeValueTranslatableContent(AttributeValueTranslatableContent),

    Category(Category),

    CategoryTranslatableContent(CategoryTranslatableContent),

    Channel(Channel),

    Collection(Collection),

    CollectionTranslatableContent(CollectionTranslatableContent),

    CustomerType(CustomerType),

    EventDeliveryAttempt(EventDeliveryAttempt),

    ExportFile(ExportFile),

    Fulfillment(Fulfillment),

    GiftCard(GiftCard),

    GiftCardEvent(GiftCardEvent),

    Group(Group),

    Invoice(Invoice),

    Menu(Menu),

    MenuItem(MenuItem),

    MenuItemTranslatableContent(MenuItemTranslatableContent),

    Order(Order),

    OrderDiscount(OrderDiscount),

    OrderEvent(OrderEvent),

    OrderLine(OrderLine),

    Page(Page),

    PageTranslatableContent(PageTranslatableContent),

    PageType(PageType),

    Payment(Payment),

    Product(Product),

    ProductChannelListing(ProductChannelListing),

    ProductMedia(ProductMedia),

    ProductTranslatableContent(ProductTranslatableContent),

    ProductType(ProductType),

    ProductVariant(ProductVariant),

    ProductVariantChannelListing(ProductVariantChannelListing),

    ProductVariantTranslatableContent(ProductVariantTranslatableContent),

    Promotion(Promotion),

    PromotionRule(PromotionRule),

    Sale(Sale),

    SaleTranslatableContent(SaleTranslatableContent),

    ShippingMethod(ShippingMethod),

    ShippingMethodTranslatableContent(ShippingMethodTranslatableContent),

    ShippingMethodType(ShippingMethodType),

    ShippingZone(ShippingZone),

    Stock(Stock),

    TaxClass(TaxClass),

    TaxConfiguration(TaxConfiguration),

    TransactionEvent(TransactionEvent),

    TransactionItem(TransactionItem),

    User(User),

    Voucher(Voucher),

    VoucherTranslatableContent(VoucherTranslatableContent),

    Warehouse(Warehouse),

    Webhook(Webhook),

}


#[derive(Interface, Clone)]
#[graphql(field(name = "metadata", method = "gen_iface_metadata", ty = "Vec<crate::common::MetadataItem>"), field(name = "privateMetadata", method = "gen_iface_private_metadata", ty = "Vec<crate::common::MetadataItem>"))]
#[graphql(name = "ObjectWithMetadata")]
pub enum ObjectWithMetadata {

    Address(crate::order::GqlAddress),

    App(App),

    Attribute(Attribute),

    Category(Category),

    Channel(Channel),

    Collection(Collection),

    CustomerType(CustomerType),

    Fulfillment(Fulfillment),

    GiftCard(GiftCard),

    Invoice(Invoice),

    Menu(Menu),

    MenuItem(MenuItem),

    Order(Order),

    OrderLine(OrderLine),

    Page(Page),

    PageType(PageType),

    Payment(Payment),

    Product(Product),

    ProductMedia(ProductMedia),

    ProductType(ProductType),

    ProductVariant(ProductVariant),

    Promotion(Promotion),

    Sale(Sale),

    ShippingMethod(ShippingMethod),

    ShippingMethodType(ShippingMethodType),

    ShippingZone(ShippingZone),

    Shop(Shop),

    TaxClass(TaxClass),

    TaxConfiguration(TaxConfiguration),

    TransactionItem(TransactionItem),

    User(User),

    Voucher(Voucher),

    Warehouse(Warehouse),

}


#[derive(Interface, Clone)]
#[graphql(field(name = "name", method = "gen_iface_name", ty = "Option<String>"))]
#[graphql(name = "PaymentMethodDetails")]
pub enum PaymentMethodDetails {

    CardPaymentMethodDetails(CardPaymentMethodDetails),

    GiftCardPaymentMethodDetails(GiftCardPaymentMethodDetails),

    OtherPaymentMethodDetails(OtherPaymentMethodDetails),

}

