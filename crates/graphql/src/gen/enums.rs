//! GraphQL Enum types and value conversion helpers.

use async_graphql::*;

#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccountConfirmModeEnum {

    #[graphql(name = "MERGE_DISABLED")]
    MERGEDISABLED,

    #[graphql(name = "REQUIRE_PASSWORD")]
    REQUIREPASSWORD,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccountErrorCode {

    #[graphql(name = "ACTIVATE_OWN_ACCOUNT")]
    ACTIVATEOWNACCOUNT,

    #[graphql(name = "ACTIVATE_SUPERUSER_ACCOUNT")]
    ACTIVATESUPERUSERACCOUNT,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "DEACTIVATE_OWN_ACCOUNT")]
    DEACTIVATEOWNACCOUNT,

    #[graphql(name = "DEACTIVATE_SUPERUSER_ACCOUNT")]
    DEACTIVATESUPERUSERACCOUNT,

    #[graphql(name = "DELETE_NON_STAFF_USER")]
    DELETENONSTAFFUSER,

    #[graphql(name = "DELETE_OWN_ACCOUNT")]
    DELETEOWNACCOUNT,

    #[graphql(name = "DELETE_STAFF_ACCOUNT")]
    DELETESTAFFACCOUNT,

    #[graphql(name = "DELETE_SUPERUSER_ACCOUNT")]
    DELETESUPERUSERACCOUNT,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INACTIVE")]
    INACTIVE,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_PASSWORD")]
    INVALIDPASSWORD,

    #[graphql(name = "LEFT_NOT_MANAGEABLE_PERMISSION")]
    LEFTNOTMANAGEABLEPERMISSION,

    #[graphql(name = "INVALID_CREDENTIALS")]
    INVALIDCREDENTIALS,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "OUT_OF_SCOPE_USER")]
    OUTOFSCOPEUSER,

    #[graphql(name = "OUT_OF_SCOPE_GROUP")]
    OUTOFSCOPEGROUP,

    #[graphql(name = "OUT_OF_SCOPE_PERMISSION")]
    OUTOFSCOPEPERMISSION,

    #[graphql(name = "PASSWORD_ENTIRELY_NUMERIC")]
    PASSWORDENTIRELYNUMERIC,

    #[graphql(name = "PASSWORD_TOO_COMMON")]
    PASSWORDTOOCOMMON,

    #[graphql(name = "PASSWORD_TOO_SHORT")]
    PASSWORDTOOSHORT,

    #[graphql(name = "PASSWORD_TOO_SIMILAR")]
    PASSWORDTOOSIMILAR,

    #[graphql(name = "PASSWORD_RESET_ALREADY_REQUESTED")]
    PASSWORDRESETALREADYREQUESTED,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "JWT_SIGNATURE_EXPIRED")]
    JWTSIGNATUREEXPIRED,

    #[graphql(name = "JWT_INVALID_TOKEN")]
    JWTINVALIDTOKEN,

    #[graphql(name = "JWT_DECODE_ERROR")]
    JWTDECODEERROR,

    #[graphql(name = "JWT_MISSING_TOKEN")]
    JWTMISSINGTOKEN,

    #[graphql(name = "JWT_INVALID_CSRF_TOKEN")]
    JWTINVALIDCSRFTOKEN,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "MISSING_CHANNEL_SLUG")]
    MISSINGCHANNELSLUG,

    #[graphql(name = "ACCOUNT_NOT_CONFIRMED")]
    ACCOUNTNOTCONFIRMED,

    #[graphql(name = "LOGIN_ATTEMPT_DELAYED")]
    LOGINATTEMPTDELAYED,

    #[graphql(name = "DISABLED_AUTHENTICATION_METHOD")]
    DISABLEDAUTHENTICATIONMETHOD,

    #[graphql(name = "UNKNOWN_IP_ADDRESS")]
    UNKNOWNIPADDRESS,

    #[graphql(name = "FILE_SIZE_LIMIT_EXCEEDED")]
    FILESIZELIMITEXCEEDED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AddressTypeEnum {

    #[graphql(name = "BILLING")]
    BILLING,

    #[graphql(name = "SHIPPING")]
    SHIPPING,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AllocationStrategyEnum {

    #[graphql(name = "PRIORITIZE_SORTING_ORDER")]
    PRIORITIZESORTINGORDER,

    #[graphql(name = "PRIORITIZE_HIGH_STOCK")]
    PRIORITIZEHIGHSTOCK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnnouncementImportanceEnum {

    #[graphql(name = "CRITICAL")]
    CRITICAL,

    #[graphql(name = "HIGH")]
    HIGH,

    #[graphql(name = "MODERATE")]
    MODERATE,

    #[graphql(name = "LOW")]
    LOW,

    #[graphql(name = "UNSET")]
    UNSET,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppErrorCode {

    #[graphql(name = "FORBIDDEN")]
    FORBIDDEN,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_STATUS")]
    INVALIDSTATUS,

    #[graphql(name = "INVALID_PERMISSION")]
    INVALIDPERMISSION,

    #[graphql(name = "INVALID_URL_FORMAT")]
    INVALIDURLFORMAT,

    #[graphql(name = "INVALID_MANIFEST_FORMAT")]
    INVALIDMANIFESTFORMAT,

    #[graphql(name = "INVALID_CUSTOM_HEADERS")]
    INVALIDCUSTOMHEADERS,

    #[graphql(name = "DUPLICATED_EXTENSION_IDENTIFIER")]
    DUPLICATEDEXTENSIONIDENTIFIER,

    #[graphql(name = "DUPLICATED_WEBHOOK_IDENTIFIER")]
    DUPLICATEDWEBHOOKIDENTIFIER,

    #[graphql(name = "MANIFEST_URL_CANT_CONNECT")]
    MANIFESTURLCANTCONNECT,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "OUT_OF_SCOPE_APP")]
    OUTOFSCOPEAPP,

    #[graphql(name = "OUT_OF_SCOPE_PERMISSION")]
    OUTOFSCOPEPERMISSION,

    #[graphql(name = "UNSUPPORTED_SALEOR_VERSION")]
    UNSUPPORTEDSALEORVERSION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppProblemCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppProblemDismissErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "OUT_OF_SCOPE_APP")]
    OUTOFSCOPEAPP,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppProblemDismissedByEnum {

    #[graphql(name = "APP")]
    APP,

    #[graphql(name = "USER")]
    USER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "CREATION_DATE")]
    CREATIONDATE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AreaUnitsEnum {

    #[graphql(name = "SQ_MM")]
    SQMM,

    #[graphql(name = "SQ_CM")]
    SQCM,

    #[graphql(name = "SQ_DM")]
    SQDM,

    #[graphql(name = "SQ_M")]
    SQM,

    #[graphql(name = "SQ_KM")]
    SQKM,

    #[graphql(name = "SQ_FT")]
    SQFT,

    #[graphql(name = "SQ_YD")]
    SQYD,

    #[graphql(name = "SQ_INCH")]
    SQINCH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeBulkCreateErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "BLANK")]
    BLANK,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "MAX_LENGTH")]
    MAXLENGTH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeBulkUpdateErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "BLANK")]
    BLANK,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "MAX_LENGTH")]
    MAXLENGTH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeChoicesSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "SLUG")]
    SLUG,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeEntityTypeEnum {

    #[graphql(name = "PAGE")]
    PAGE,

    #[graphql(name = "PRODUCT")]
    PRODUCT,

    #[graphql(name = "PRODUCT_VARIANT")]
    PRODUCTVARIANT,

    #[graphql(name = "CATEGORY")]
    CATEGORY,

    #[graphql(name = "COLLECTION")]
    COLLECTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeInputTypeEnum {

    #[graphql(name = "DROPDOWN")]
    DROPDOWN,

    #[graphql(name = "MULTISELECT")]
    MULTISELECT,

    #[graphql(name = "FILE")]
    FILE,

    #[graphql(name = "REFERENCE")]
    REFERENCE,

    #[graphql(name = "SINGLE_REFERENCE")]
    SINGLEREFERENCE,

    #[graphql(name = "NUMERIC")]
    NUMERIC,

    #[graphql(name = "RICH_TEXT")]
    RICHTEXT,

    #[graphql(name = "PLAIN_TEXT")]
    PLAINTEXT,

    #[graphql(name = "SWATCH")]
    SWATCH,

    #[graphql(name = "BOOLEAN")]
    BOOLEAN,

    #[graphql(name = "DATE")]
    DATE,

    #[graphql(name = "DATE_TIME")]
    DATETIME,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "SLUG")]
    SLUG,

    #[graphql(name = "VALUE_REQUIRED")]
    VALUEREQUIRED,

    #[graphql(name = "IS_VARIANT_ONLY")]
    ISVARIANTONLY,

    #[graphql(name = "VISIBLE_IN_STOREFRONT")]
    VISIBLEINSTOREFRONT,

    #[graphql(name = "FILTERABLE_IN_STOREFRONT")]
    FILTERABLEINSTOREFRONT,

    #[graphql(name = "FILTERABLE_IN_DASHBOARD")]
    FILTERABLEINDASHBOARD,

    #[graphql(name = "STOREFRONT_SEARCH_POSITION")]
    STOREFRONTSEARCHPOSITION,

    #[graphql(name = "AVAILABLE_IN_GRID")]
    AVAILABLEINGRID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeTranslateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeTypeEnum {

    #[graphql(name = "PRODUCT_TYPE")]
    PRODUCTTYPE,

    #[graphql(name = "PAGE_TYPE")]
    PAGETYPE,

    #[graphql(name = "CUSTOMER_TYPE")]
    CUSTOMERTYPE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttributeValueTranslateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CategorySortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "PRODUCT_COUNT")]
    PRODUCTCOUNT,

    #[graphql(name = "SUBCATEGORY_COUNT")]
    SUBCATEGORYCOUNT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChannelErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "CHANNELS_CURRENCY_MUST_BE_THE_SAME")]
    CHANNELSCURRENCYMUSTBETHESAME,

    #[graphql(name = "CHANNEL_WITH_ORDERS")]
    CHANNELWITHORDERS,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutAuthorizeStatusEnum {

    #[graphql(name = "NONE")]
    NONE,

    #[graphql(name = "PARTIAL")]
    PARTIAL,

    #[graphql(name = "FULL")]
    FULL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutChargeStatusEnum {

    #[graphql(name = "NONE")]
    NONE,

    #[graphql(name = "PARTIAL")]
    PARTIAL,

    #[graphql(name = "FULL")]
    FULL,

    #[graphql(name = "OVERCHARGED")]
    OVERCHARGED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutCreateFromOrderErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "ORDER_NOT_FOUND")]
    ORDERNOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "TAX_ERROR")]
    TAXERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutCreateFromOrderUnavailableVariantErrorCode {

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "PRODUCT_UNAVAILABLE_FOR_PURCHASE")]
    PRODUCTUNAVAILABLEFORPURCHASE,

    #[graphql(name = "UNAVAILABLE_VARIANT_IN_CHANNEL")]
    UNAVAILABLEVARIANTINCHANNEL,

    #[graphql(name = "PRODUCT_NOT_PUBLISHED")]
    PRODUCTNOTPUBLISHED,

    #[graphql(name = "QUANTITY_GREATER_THAN_LIMIT")]
    QUANTITYGREATERTHANLIMIT,

    #[graphql(name = "INSUFFICIENT_STOCK")]
    INSUFFICIENTSTOCK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutErrorCode {

    #[graphql(name = "BILLING_ADDRESS_NOT_SET")]
    BILLINGADDRESSNOTSET,

    #[graphql(name = "CHECKOUT_NOT_FULLY_PAID")]
    CHECKOUTNOTFULLYPAID,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "PRODUCT_NOT_PUBLISHED")]
    PRODUCTNOTPUBLISHED,

    #[graphql(name = "PRODUCT_UNAVAILABLE_FOR_PURCHASE")]
    PRODUCTUNAVAILABLEFORPURCHASE,

    #[graphql(name = "INSUFFICIENT_STOCK")]
    INSUFFICIENTSTOCK,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_SHIPPING_METHOD")]
    INVALIDSHIPPINGMETHOD,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "PAYMENT_ERROR")]
    PAYMENTERROR,

    #[graphql(name = "PRICE_OVERRIDE_REASON_WITHOUT_OVERRIDE")]
    PRICEOVERRIDEREASONWITHOUTOVERRIDE,

    #[graphql(name = "QUANTITY_GREATER_THAN_LIMIT")]
    QUANTITYGREATERTHANLIMIT,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "SHIPPING_ADDRESS_NOT_SET")]
    SHIPPINGADDRESSNOTSET,

    #[graphql(name = "SHIPPING_METHOD_NOT_APPLICABLE")]
    SHIPPINGMETHODNOTAPPLICABLE,

    #[graphql(name = "DELIVERY_METHOD_NOT_APPLICABLE")]
    DELIVERYMETHODNOTAPPLICABLE,

    #[graphql(name = "SHIPPING_METHOD_NOT_SET")]
    SHIPPINGMETHODNOTSET,

    #[graphql(name = "SHIPPING_NOT_REQUIRED")]
    SHIPPINGNOTREQUIRED,

    #[graphql(name = "TAX_ERROR")]
    TAXERROR,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "VOUCHER_NOT_APPLICABLE")]
    VOUCHERNOTAPPLICABLE,

    #[graphql(name = "GIFT_CARD_NOT_APPLICABLE")]
    GIFTCARDNOTAPPLICABLE,

    #[graphql(name = "ZERO_QUANTITY")]
    ZEROQUANTITY,

    #[graphql(name = "MISSING_CHANNEL_SLUG")]
    MISSINGCHANNELSLUG,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "UNAVAILABLE_VARIANT_IN_CHANNEL")]
    UNAVAILABLEVARIANTINCHANNEL,

    #[graphql(name = "EMAIL_NOT_SET")]
    EMAILNOTSET,

    #[graphql(name = "NO_LINES")]
    NOLINES,

    #[graphql(name = "INACTIVE_PAYMENT")]
    INACTIVEPAYMENT,

    #[graphql(name = "NON_EDITABLE_GIFT_LINE")]
    NONEDITABLEGIFTLINE,

    #[graphql(name = "NON_REMOVABLE_GIFT_LINE")]
    NONREMOVABLEGIFTLINE,

    #[graphql(name = "SHIPPING_CHANGE_FORBIDDEN")]
    SHIPPINGCHANGEFORBIDDEN,

    #[graphql(name = "MISSING_ADDRESS_DATA")]
    MISSINGADDRESSDATA,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckoutSortField {

    #[graphql(name = "CREATION_DATE")]
    CREATIONDATE,

    #[graphql(name = "CUSTOMER")]
    CUSTOMER,

    #[graphql(name = "PAYMENT")]
    PAYMENT,

    #[graphql(name = "RANK")]
    RANK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CircuitBreakerStateEnum {

    #[graphql(name = "CLOSED")]
    CLOSED,

    #[graphql(name = "HALF_OPEN")]
    HALFOPEN,

    #[graphql(name = "OPEN")]
    OPEN,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionErrorCode {

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "CANNOT_MANAGE_PRODUCT_WITHOUT_VARIANT")]
    CANNOTMANAGEPRODUCTWITHOUTVARIANT,

    #[graphql(name = "FILE_SIZE_LIMIT_EXCEEDED")]
    FILESIZELIMITEXCEEDED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionPublished {

    #[graphql(name = "PUBLISHED")]
    PUBLISHED,

    #[graphql(name = "HIDDEN")]
    HIDDEN,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CollectionSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "AVAILABILITY")]
    AVAILABILITY,

    #[graphql(name = "PRODUCT_COUNT")]
    PRODUCTCOUNT,

    #[graphql(name = "PUBLICATION_DATE")]
    PUBLICATIONDATE,

    #[graphql(name = "PUBLISHED_AT")]
    PUBLISHEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConfigurationTypeFieldEnum {

    #[graphql(name = "STRING")]
    STRING,

    #[graphql(name = "MULTILINE")]
    MULTILINE,

    #[graphql(name = "BOOLEAN")]
    BOOLEAN,

    #[graphql(name = "SECRET")]
    SECRET,

    #[graphql(name = "PASSWORD")]
    PASSWORD,

    #[graphql(name = "SECRETMULTILINE")]
    SECRETMULTILINE,

    #[graphql(name = "OUTPUT")]
    OUTPUT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CountryCode {

    #[graphql(name = "AF")]
    AF,

    #[graphql(name = "AX")]
    AX,

    #[graphql(name = "AL")]
    AL,

    #[graphql(name = "DZ")]
    DZ,

    #[graphql(name = "AS")]
    AS,

    #[graphql(name = "AD")]
    AD,

    #[graphql(name = "AO")]
    AO,

    #[graphql(name = "AI")]
    AI,

    #[graphql(name = "AQ")]
    AQ,

    #[graphql(name = "AG")]
    AG,

    #[graphql(name = "AR")]
    AR,

    #[graphql(name = "AM")]
    AM,

    #[graphql(name = "AW")]
    AW,

    #[graphql(name = "AU")]
    AU,

    #[graphql(name = "AT")]
    AT,

    #[graphql(name = "AZ")]
    AZ,

    #[graphql(name = "BS")]
    BS,

    #[graphql(name = "BH")]
    BH,

    #[graphql(name = "BD")]
    BD,

    #[graphql(name = "BB")]
    BB,

    #[graphql(name = "BY")]
    BY,

    #[graphql(name = "BE")]
    BE,

    #[graphql(name = "BZ")]
    BZ,

    #[graphql(name = "BJ")]
    BJ,

    #[graphql(name = "BM")]
    BM,

    #[graphql(name = "BT")]
    BT,

    #[graphql(name = "BO")]
    BO,

    #[graphql(name = "BQ")]
    BQ,

    #[graphql(name = "BA")]
    BA,

    #[graphql(name = "BW")]
    BW,

    #[graphql(name = "BV")]
    BV,

    #[graphql(name = "BR")]
    BR,

    #[graphql(name = "IO")]
    IO,

    #[graphql(name = "BN")]
    BN,

    #[graphql(name = "BG")]
    BG,

    #[graphql(name = "BF")]
    BF,

    #[graphql(name = "BI")]
    BI,

    #[graphql(name = "CV")]
    CV,

    #[graphql(name = "KH")]
    KH,

    #[graphql(name = "CM")]
    CM,

    #[graphql(name = "CA")]
    CA,

    #[graphql(name = "KY")]
    KY,

    #[graphql(name = "CF")]
    CF,

    #[graphql(name = "TD")]
    TD,

    #[graphql(name = "CL")]
    CL,

    #[graphql(name = "CN")]
    CN,

    #[graphql(name = "CX")]
    CX,

    #[graphql(name = "CC")]
    CC,

    #[graphql(name = "CO")]
    CO,

    #[graphql(name = "KM")]
    KM,

    #[graphql(name = "CG")]
    CG,

    #[graphql(name = "CD")]
    CD,

    #[graphql(name = "CK")]
    CK,

    #[graphql(name = "CR")]
    CR,

    #[graphql(name = "CI")]
    CI,

    #[graphql(name = "HR")]
    HR,

    #[graphql(name = "CU")]
    CU,

    #[graphql(name = "CW")]
    CW,

    #[graphql(name = "CY")]
    CY,

    #[graphql(name = "CZ")]
    CZ,

    #[graphql(name = "DK")]
    DK,

    #[graphql(name = "DJ")]
    DJ,

    #[graphql(name = "DM")]
    DM,

    #[graphql(name = "DO")]
    DO,

    #[graphql(name = "EC")]
    EC,

    #[graphql(name = "EG")]
    EG,

    #[graphql(name = "SV")]
    SV,

    #[graphql(name = "GQ")]
    GQ,

    #[graphql(name = "ER")]
    ER,

    #[graphql(name = "EE")]
    EE,

    #[graphql(name = "SZ")]
    SZ,

    #[graphql(name = "ET")]
    ET,

    #[graphql(name = "EU")]
    EU,

    #[graphql(name = "FK")]
    FK,

    #[graphql(name = "FO")]
    FO,

    #[graphql(name = "FJ")]
    FJ,

    #[graphql(name = "FI")]
    FI,

    #[graphql(name = "FR")]
    FR,

    #[graphql(name = "GF")]
    GF,

    #[graphql(name = "PF")]
    PF,

    #[graphql(name = "TF")]
    TF,

    #[graphql(name = "GA")]
    GA,

    #[graphql(name = "GM")]
    GM,

    #[graphql(name = "GE")]
    GE,

    #[graphql(name = "DE")]
    DE,

    #[graphql(name = "GH")]
    GH,

    #[graphql(name = "GI")]
    GI,

    #[graphql(name = "GR")]
    GR,

    #[graphql(name = "GL")]
    GL,

    #[graphql(name = "GD")]
    GD,

    #[graphql(name = "GP")]
    GP,

    #[graphql(name = "GU")]
    GU,

    #[graphql(name = "GT")]
    GT,

    #[graphql(name = "GG")]
    GG,

    #[graphql(name = "GN")]
    GN,

    #[graphql(name = "GW")]
    GW,

    #[graphql(name = "GY")]
    GY,

    #[graphql(name = "HT")]
    HT,

    #[graphql(name = "HM")]
    HM,

    #[graphql(name = "VA")]
    VA,

    #[graphql(name = "HN")]
    HN,

    #[graphql(name = "HK")]
    HK,

    #[graphql(name = "HU")]
    HU,

    #[graphql(name = "IS")]
    IS,

    #[graphql(name = "IN")]
    IN,

    #[graphql(name = "ID")]
    ID,

    #[graphql(name = "IR")]
    IR,

    #[graphql(name = "IQ")]
    IQ,

    #[graphql(name = "IE")]
    IE,

    #[graphql(name = "IM")]
    IM,

    #[graphql(name = "IL")]
    IL,

    #[graphql(name = "IT")]
    IT,

    #[graphql(name = "JM")]
    JM,

    #[graphql(name = "JP")]
    JP,

    #[graphql(name = "JE")]
    JE,

    #[graphql(name = "JO")]
    JO,

    #[graphql(name = "KZ")]
    KZ,

    #[graphql(name = "KE")]
    KE,

    #[graphql(name = "KI")]
    KI,

    #[graphql(name = "XK")]
    XK,

    #[graphql(name = "KW")]
    KW,

    #[graphql(name = "KG")]
    KG,

    #[graphql(name = "LA")]
    LA,

    #[graphql(name = "LV")]
    LV,

    #[graphql(name = "LB")]
    LB,

    #[graphql(name = "LS")]
    LS,

    #[graphql(name = "LR")]
    LR,

    #[graphql(name = "LY")]
    LY,

    #[graphql(name = "LI")]
    LI,

    #[graphql(name = "LT")]
    LT,

    #[graphql(name = "LU")]
    LU,

    #[graphql(name = "MO")]
    MO,

    #[graphql(name = "MG")]
    MG,

    #[graphql(name = "MW")]
    MW,

    #[graphql(name = "MY")]
    MY,

    #[graphql(name = "MV")]
    MV,

    #[graphql(name = "ML")]
    ML,

    #[graphql(name = "MT")]
    MT,

    #[graphql(name = "MH")]
    MH,

    #[graphql(name = "MQ")]
    MQ,

    #[graphql(name = "MR")]
    MR,

    #[graphql(name = "MU")]
    MU,

    #[graphql(name = "YT")]
    YT,

    #[graphql(name = "MX")]
    MX,

    #[graphql(name = "FM")]
    FM,

    #[graphql(name = "MD")]
    MD,

    #[graphql(name = "MC")]
    MC,

    #[graphql(name = "MN")]
    MN,

    #[graphql(name = "ME")]
    ME,

    #[graphql(name = "MS")]
    MS,

    #[graphql(name = "MA")]
    MA,

    #[graphql(name = "MZ")]
    MZ,

    #[graphql(name = "MM")]
    MM,

    #[graphql(name = "NA")]
    NA,

    #[graphql(name = "NR")]
    NR,

    #[graphql(name = "NP")]
    NP,

    #[graphql(name = "NL")]
    NL,

    #[graphql(name = "NC")]
    NC,

    #[graphql(name = "NZ")]
    NZ,

    #[graphql(name = "NI")]
    NI,

    #[graphql(name = "NE")]
    NE,

    #[graphql(name = "NG")]
    NG,

    #[graphql(name = "NU")]
    NU,

    #[graphql(name = "NF")]
    NF,

    #[graphql(name = "KP")]
    KP,

    #[graphql(name = "MK")]
    MK,

    #[graphql(name = "MP")]
    MP,

    #[graphql(name = "NO")]
    NO,

    #[graphql(name = "OM")]
    OM,

    #[graphql(name = "PK")]
    PK,

    #[graphql(name = "PW")]
    PW,

    #[graphql(name = "PS")]
    PS,

    #[graphql(name = "PA")]
    PA,

    #[graphql(name = "PG")]
    PG,

    #[graphql(name = "PY")]
    PY,

    #[graphql(name = "PE")]
    PE,

    #[graphql(name = "PH")]
    PH,

    #[graphql(name = "PN")]
    PN,

    #[graphql(name = "PL")]
    PL,

    #[graphql(name = "PT")]
    PT,

    #[graphql(name = "PR")]
    PR,

    #[graphql(name = "QA")]
    QA,

    #[graphql(name = "RE")]
    RE,

    #[graphql(name = "RO")]
    RO,

    #[graphql(name = "RU")]
    RU,

    #[graphql(name = "RW")]
    RW,

    #[graphql(name = "BL")]
    BL,

    #[graphql(name = "SH")]
    SH,

    #[graphql(name = "KN")]
    KN,

    #[graphql(name = "LC")]
    LC,

    #[graphql(name = "MF")]
    MF,

    #[graphql(name = "PM")]
    PM,

    #[graphql(name = "VC")]
    VC,

    #[graphql(name = "WS")]
    WS,

    #[graphql(name = "SM")]
    SM,

    #[graphql(name = "ST")]
    ST,

    #[graphql(name = "SA")]
    SA,

    #[graphql(name = "SN")]
    SN,

    #[graphql(name = "RS")]
    RS,

    #[graphql(name = "SC")]
    SC,

    #[graphql(name = "SL")]
    SL,

    #[graphql(name = "SG")]
    SG,

    #[graphql(name = "SX")]
    SX,

    #[graphql(name = "SK")]
    SK,

    #[graphql(name = "SI")]
    SI,

    #[graphql(name = "SB")]
    SB,

    #[graphql(name = "SO")]
    SO,

    #[graphql(name = "ZA")]
    ZA,

    #[graphql(name = "GS")]
    GS,

    #[graphql(name = "KR")]
    KR,

    #[graphql(name = "SS")]
    SS,

    #[graphql(name = "ES")]
    ES,

    #[graphql(name = "LK")]
    LK,

    #[graphql(name = "SD")]
    SD,

    #[graphql(name = "SR")]
    SR,

    #[graphql(name = "SJ")]
    SJ,

    #[graphql(name = "SE")]
    SE,

    #[graphql(name = "CH")]
    CH,

    #[graphql(name = "SY")]
    SY,

    #[graphql(name = "TW")]
    TW,

    #[graphql(name = "TJ")]
    TJ,

    #[graphql(name = "TZ")]
    TZ,

    #[graphql(name = "TH")]
    TH,

    #[graphql(name = "TL")]
    TL,

    #[graphql(name = "TG")]
    TG,

    #[graphql(name = "TK")]
    TK,

    #[graphql(name = "TO")]
    TO,

    #[graphql(name = "TT")]
    TT,

    #[graphql(name = "TN")]
    TN,

    #[graphql(name = "TR")]
    TR,

    #[graphql(name = "TM")]
    TM,

    #[graphql(name = "TC")]
    TC,

    #[graphql(name = "TV")]
    TV,

    #[graphql(name = "UG")]
    UG,

    #[graphql(name = "UA")]
    UA,

    #[graphql(name = "AE")]
    AE,

    #[graphql(name = "GB")]
    GB,

    #[graphql(name = "UM")]
    UM,

    #[graphql(name = "US")]
    US,

    #[graphql(name = "UY")]
    UY,

    #[graphql(name = "UZ")]
    UZ,

    #[graphql(name = "VU")]
    VU,

    #[graphql(name = "VE")]
    VE,

    #[graphql(name = "VN")]
    VN,

    #[graphql(name = "VG")]
    VG,

    #[graphql(name = "VI")]
    VI,

    #[graphql(name = "WF")]
    WF,

    #[graphql(name = "EH")]
    EH,

    #[graphql(name = "YE")]
    YE,

    #[graphql(name = "ZM")]
    ZM,

    #[graphql(name = "ZW")]
    ZW,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerBulkUpdateErrorCode {

    #[graphql(name = "BLANK")]
    BLANK,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "MAX_LENGTH")]
    MAXLENGTH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerEventsEnum {

    #[graphql(name = "ACCOUNT_CREATED")]
    ACCOUNTCREATED,

    #[graphql(name = "ACCOUNT_ACTIVATED")]
    ACCOUNTACTIVATED,

    #[graphql(name = "ACCOUNT_DEACTIVATED")]
    ACCOUNTDEACTIVATED,

    #[graphql(name = "PASSWORD_RESET_LINK_SENT")]
    PASSWORDRESETLINKSENT,

    #[graphql(name = "PASSWORD_RESET")]
    PASSWORDRESET,

    #[graphql(name = "EMAIL_CHANGED_REQUEST")]
    EMAILCHANGEDREQUEST,

    #[graphql(name = "PASSWORD_CHANGED")]
    PASSWORDCHANGED,

    #[graphql(name = "EMAIL_CHANGED")]
    EMAILCHANGED,

    #[graphql(name = "PLACED_ORDER")]
    PLACEDORDER,

    #[graphql(name = "NOTE_ADDED_TO_ORDER")]
    NOTEADDEDTOORDER,

    #[graphql(name = "DIGITAL_LINK_DOWNLOADED")]
    DIGITALLINKDOWNLOADED,

    #[graphql(name = "CUSTOMER_DELETED")]
    CUSTOMERDELETED,

    #[graphql(name = "NAME_ASSIGNED")]
    NAMEASSIGNED,

    #[graphql(name = "EMAIL_ASSIGNED")]
    EMAILASSIGNED,

    #[graphql(name = "NOTE_ADDED")]
    NOTEADDED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeAssignAttributesErrorCode {

    #[graphql(name = "ATTRIBUTE_ALREADY_ASSIGNED")]
    ATTRIBUTEALREADYASSIGNED,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeDeleteErrorCode {

    #[graphql(name = "CANNOT_DELETE_DEFAULT")]
    CANNOTDELETEDEFAULT,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeReorderAttributesErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "SLUG")]
    SLUG,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeUnassignAttributesErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CustomerTypeUpdateErrorCode {

    #[graphql(name = "CANNOT_UNSET_DEFAULT")]
    CANNOTUNSETDEFAULT,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeliveryOptionsCalculateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID")]
    INVALID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiscountErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "CANNOT_MANAGE_PRODUCT_WITHOUT_VARIANT")]
    CANNOTMANAGEPRODUCTWITHOUTVARIANT,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "VOUCHER_ALREADY_USED")]
    VOUCHERALREADYUSED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiscountStatusEnum {

    #[graphql(name = "ACTIVE")]
    ACTIVE,

    #[graphql(name = "EXPIRED")]
    EXPIRED,

    #[graphql(name = "SCHEDULED")]
    SCHEDULED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DiscountValueTypeEnum {

    #[graphql(name = "FIXED")]
    FIXED,

    #[graphql(name = "PERCENTAGE")]
    PERCENTAGE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum DistanceUnitsEnum {

    #[graphql(name = "MM")]
    MM,

    #[graphql(name = "CM")]
    CM,

    #[graphql(name = "DM")]
    DM,

    #[graphql(name = "M")]
    M,

    #[graphql(name = "KM")]
    KM,

    #[graphql(name = "FT")]
    FT,

    #[graphql(name = "YD")]
    YD,

    #[graphql(name = "INCH")]
    INCH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ErrorPolicyEnum {

    #[graphql(name = "IGNORE_FAILED")]
    IGNOREFAILED,

    #[graphql(name = "REJECT_EVERYTHING")]
    REJECTEVERYTHING,

    #[graphql(name = "REJECT_FAILED_ROWS")]
    REJECTFAILEDROWS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventDeliveryAttemptSortField {

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventDeliverySortField {

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EventDeliveryStatusEnum {

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "SUCCESS")]
    SUCCESS,

    #[graphql(name = "FAILED")]
    FAILED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportEventsEnum {

    #[graphql(name = "EXPORT_PENDING")]
    EXPORTPENDING,

    #[graphql(name = "EXPORT_SUCCESS")]
    EXPORTSUCCESS,

    #[graphql(name = "EXPORT_FAILED")]
    EXPORTFAILED,

    #[graphql(name = "EXPORT_DELETED")]
    EXPORTDELETED,

    #[graphql(name = "EXPORTED_FILE_SENT")]
    EXPORTEDFILESENT,

    #[graphql(name = "EXPORT_FAILED_INFO_SENT")]
    EXPORTFAILEDINFOSENT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportFileSortField {

    #[graphql(name = "STATUS")]
    STATUS,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "UPDATED_AT")]
    UPDATEDAT,

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExportScope {

    #[graphql(name = "ALL")]
    ALL,

    #[graphql(name = "IDS")]
    IDS,

    #[graphql(name = "FILTER")]
    FILTER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExternalNotificationErrorCodes {

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID_MODEL_TYPE")]
    INVALIDMODELTYPE,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileTypesEnum {

    #[graphql(name = "CSV")]
    CSV,

    #[graphql(name = "XLSX")]
    XLSX,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
#[graphql(name = "LegacyFulfillmentStatus")]
pub enum FulfillmentStatus {

    #[graphql(name = "FULFILLED")]
    FULFILLED,

    #[graphql(name = "REFUNDED")]
    REFUNDED,

    #[graphql(name = "RETURNED")]
    RETURNED,

    #[graphql(name = "REPLACED")]
    REPLACED,

    #[graphql(name = "REFUNDED_AND_RETURNED")]
    REFUNDEDANDRETURNED,

    #[graphql(name = "CANCELED")]
    CANCELED,

    #[graphql(name = "WAITING_FOR_APPROVAL")]
    WAITINGFORAPPROVAL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftCardErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "EXPIRED_GIFT_CARD")]
    EXPIREDGIFTCARD,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "CANNOT_ASSIGN")]
    CANNOTASSIGN,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftCardEventsEnum {

    #[graphql(name = "ISSUED")]
    ISSUED,

    #[graphql(name = "BOUGHT")]
    BOUGHT,

    #[graphql(name = "UPDATED")]
    UPDATED,

    #[graphql(name = "ACTIVATED")]
    ACTIVATED,

    #[graphql(name = "DEACTIVATED")]
    DEACTIVATED,

    #[graphql(name = "BALANCE_RESET")]
    BALANCERESET,

    #[graphql(name = "EXPIRY_DATE_UPDATED")]
    EXPIRYDATEUPDATED,

    #[graphql(name = "TAGS_UPDATED")]
    TAGSUPDATED,

    #[graphql(name = "SENT_TO_CUSTOMER")]
    SENTTOCUSTOMER,

    #[graphql(name = "RESENT")]
    RESENT,

    #[graphql(name = "NOTE_ADDED")]
    NOTEADDED,

    #[graphql(name = "USED_IN_ORDER")]
    USEDINORDER,

    #[graphql(name = "REFUNDED_IN_ORDER")]
    REFUNDEDINORDER,

    #[graphql(name = "BALANCE_ADJUSTED")]
    BALANCEADJUSTED,

    #[graphql(name = "ASSIGNED_TO_USER")]
    ASSIGNEDTOUSER,

    #[graphql(name = "UNASSIGNED_FROM_USER")]
    UNASSIGNEDFROMUSER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftCardSettingsErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftCardSettingsExpiryTypeEnum {

    #[graphql(name = "NEVER_EXPIRE")]
    NEVEREXPIRE,

    #[graphql(name = "EXPIRY_PERIOD")]
    EXPIRYPERIOD,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GiftCardSortField {

    #[graphql(name = "PRODUCT")]
    PRODUCT,

    #[graphql(name = "USED_BY")]
    USEDBY,

    #[graphql(name = "CURRENT_BALANCE")]
    CURRENTBALANCE,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "RANK")]
    RANK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvoiceErrorCode {

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "NOT_READY")]
    NOTREADY,

    #[graphql(name = "URL_NOT_SET")]
    URLNOTSET,

    #[graphql(name = "EMAIL_NOT_SET")]
    EMAILNOTSET,

    #[graphql(name = "NUMBER_NOT_SET")]
    NUMBERNOTSET,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID_STATUS")]
    INVALIDSTATUS,

    #[graphql(name = "NO_INVOICE_PLUGIN")]
    NOINVOICEPLUGIN,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobStatusEnum {

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "SUCCESS")]
    SUCCESS,

    #[graphql(name = "FAILED")]
    FAILED,

    #[graphql(name = "DELETED")]
    DELETED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LanguageCodeEnum {

    #[graphql(name = "AF")]
    AF,

    #[graphql(name = "AF_NA")]
    AFNA,

    #[graphql(name = "AF_ZA")]
    AFZA,

    #[graphql(name = "AGQ")]
    AGQ,

    #[graphql(name = "AGQ_CM")]
    AGQCM,

    #[graphql(name = "AK")]
    AK,

    #[graphql(name = "AK_GH")]
    AKGH,

    #[graphql(name = "AM")]
    AM,

    #[graphql(name = "AM_ET")]
    AMET,

    #[graphql(name = "AR")]
    AR,

    #[graphql(name = "AR_AE")]
    ARAE,

    #[graphql(name = "AR_BH")]
    ARBH,

    #[graphql(name = "AR_DJ")]
    ARDJ,

    #[graphql(name = "AR_DZ")]
    ARDZ,

    #[graphql(name = "AR_EG")]
    AREG,

    #[graphql(name = "AR_EH")]
    AREH,

    #[graphql(name = "AR_ER")]
    ARER,

    #[graphql(name = "AR_IL")]
    ARIL,

    #[graphql(name = "AR_IQ")]
    ARIQ,

    #[graphql(name = "AR_JO")]
    ARJO,

    #[graphql(name = "AR_KM")]
    ARKM,

    #[graphql(name = "AR_KW")]
    ARKW,

    #[graphql(name = "AR_LB")]
    ARLB,

    #[graphql(name = "AR_LY")]
    ARLY,

    #[graphql(name = "AR_MA")]
    ARMA,

    #[graphql(name = "AR_MR")]
    ARMR,

    #[graphql(name = "AR_OM")]
    AROM,

    #[graphql(name = "AR_PS")]
    ARPS,

    #[graphql(name = "AR_QA")]
    ARQA,

    #[graphql(name = "AR_SA")]
    ARSA,

    #[graphql(name = "AR_SD")]
    ARSD,

    #[graphql(name = "AR_SO")]
    ARSO,

    #[graphql(name = "AR_SS")]
    ARSS,

    #[graphql(name = "AR_SY")]
    ARSY,

    #[graphql(name = "AR_TD")]
    ARTD,

    #[graphql(name = "AR_TN")]
    ARTN,

    #[graphql(name = "AR_YE")]
    ARYE,

    #[graphql(name = "AS")]
    AS,

    #[graphql(name = "AS_IN")]
    ASIN,

    #[graphql(name = "ASA")]
    ASA,

    #[graphql(name = "ASA_TZ")]
    ASATZ,

    #[graphql(name = "AST")]
    AST,

    #[graphql(name = "AST_ES")]
    ASTES,

    #[graphql(name = "AZ")]
    AZ,

    #[graphql(name = "AZ_CYRL")]
    AZCYRL,

    #[graphql(name = "AZ_CYRL_AZ")]
    AZCYRLAZ,

    #[graphql(name = "AZ_LATN")]
    AZLATN,

    #[graphql(name = "AZ_LATN_AZ")]
    AZLATNAZ,

    #[graphql(name = "BAS")]
    BAS,

    #[graphql(name = "BAS_CM")]
    BASCM,

    #[graphql(name = "BE")]
    BE,

    #[graphql(name = "BE_BY")]
    BEBY,

    #[graphql(name = "BEM")]
    BEM,

    #[graphql(name = "BEM_ZM")]
    BEMZM,

    #[graphql(name = "BEZ")]
    BEZ,

    #[graphql(name = "BEZ_TZ")]
    BEZTZ,

    #[graphql(name = "BG")]
    BG,

    #[graphql(name = "BG_BG")]
    BGBG,

    #[graphql(name = "BM")]
    BM,

    #[graphql(name = "BM_ML")]
    BMML,

    #[graphql(name = "BN")]
    BN,

    #[graphql(name = "BN_BD")]
    BNBD,

    #[graphql(name = "BN_IN")]
    BNIN,

    #[graphql(name = "BO")]
    BO,

    #[graphql(name = "BO_CN")]
    BOCN,

    #[graphql(name = "BO_IN")]
    BOIN,

    #[graphql(name = "BR")]
    BR,

    #[graphql(name = "BR_FR")]
    BRFR,

    #[graphql(name = "BRX")]
    BRX,

    #[graphql(name = "BRX_IN")]
    BRXIN,

    #[graphql(name = "BS")]
    BS,

    #[graphql(name = "BS_CYRL")]
    BSCYRL,

    #[graphql(name = "BS_CYRL_BA")]
    BSCYRLBA,

    #[graphql(name = "BS_LATN")]
    BSLATN,

    #[graphql(name = "BS_LATN_BA")]
    BSLATNBA,

    #[graphql(name = "CA")]
    CA,

    #[graphql(name = "CA_AD")]
    CAAD,

    #[graphql(name = "CA_ES")]
    CAES,

    #[graphql(name = "CA_ES_VALENCIA")]
    CAESVALENCIA,

    #[graphql(name = "CA_FR")]
    CAFR,

    #[graphql(name = "CA_IT")]
    CAIT,

    #[graphql(name = "CCP")]
    CCP,

    #[graphql(name = "CCP_BD")]
    CCPBD,

    #[graphql(name = "CCP_IN")]
    CCPIN,

    #[graphql(name = "CE")]
    CE,

    #[graphql(name = "CE_RU")]
    CERU,

    #[graphql(name = "CEB")]
    CEB,

    #[graphql(name = "CEB_PH")]
    CEBPH,

    #[graphql(name = "CGG")]
    CGG,

    #[graphql(name = "CGG_UG")]
    CGGUG,

    #[graphql(name = "CHR")]
    CHR,

    #[graphql(name = "CHR_US")]
    CHRUS,

    #[graphql(name = "CKB")]
    CKB,

    #[graphql(name = "CKB_IQ")]
    CKBIQ,

    #[graphql(name = "CKB_IR")]
    CKBIR,

    #[graphql(name = "CS")]
    CS,

    #[graphql(name = "CS_CZ")]
    CSCZ,

    #[graphql(name = "CU")]
    CU,

    #[graphql(name = "CU_RU")]
    CURU,

    #[graphql(name = "CY")]
    CY,

    #[graphql(name = "CY_GB")]
    CYGB,

    #[graphql(name = "DA")]
    DA,

    #[graphql(name = "DA_DK")]
    DADK,

    #[graphql(name = "DA_GL")]
    DAGL,

    #[graphql(name = "DAV")]
    DAV,

    #[graphql(name = "DAV_KE")]
    DAVKE,

    #[graphql(name = "DE")]
    DE,

    #[graphql(name = "DE_AT")]
    DEAT,

    #[graphql(name = "DE_BE")]
    DEBE,

    #[graphql(name = "DE_CH")]
    DECH,

    #[graphql(name = "DE_DE")]
    DEDE,

    #[graphql(name = "DE_IT")]
    DEIT,

    #[graphql(name = "DE_LI")]
    DELI,

    #[graphql(name = "DE_LU")]
    DELU,

    #[graphql(name = "DJE")]
    DJE,

    #[graphql(name = "DJE_NE")]
    DJENE,

    #[graphql(name = "DSB")]
    DSB,

    #[graphql(name = "DSB_DE")]
    DSBDE,

    #[graphql(name = "DUA")]
    DUA,

    #[graphql(name = "DUA_CM")]
    DUACM,

    #[graphql(name = "DYO")]
    DYO,

    #[graphql(name = "DYO_SN")]
    DYOSN,

    #[graphql(name = "DZ")]
    DZ,

    #[graphql(name = "DZ_BT")]
    DZBT,

    #[graphql(name = "EBU")]
    EBU,

    #[graphql(name = "EBU_KE")]
    EBUKE,

    #[graphql(name = "EE")]
    EE,

    #[graphql(name = "EE_GH")]
    EEGH,

    #[graphql(name = "EE_TG")]
    EETG,

    #[graphql(name = "EL")]
    EL,

    #[graphql(name = "EL_CY")]
    ELCY,

    #[graphql(name = "EL_GR")]
    ELGR,

    #[graphql(name = "EN")]
    EN,

    #[graphql(name = "EN_AE")]
    ENAE,

    #[graphql(name = "EN_AG")]
    ENAG,

    #[graphql(name = "EN_AI")]
    ENAI,

    #[graphql(name = "EN_AS")]
    ENAS,

    #[graphql(name = "EN_AT")]
    ENAT,

    #[graphql(name = "EN_AU")]
    ENAU,

    #[graphql(name = "EN_BB")]
    ENBB,

    #[graphql(name = "EN_BE")]
    ENBE,

    #[graphql(name = "EN_BI")]
    ENBI,

    #[graphql(name = "EN_BM")]
    ENBM,

    #[graphql(name = "EN_BS")]
    ENBS,

    #[graphql(name = "EN_BW")]
    ENBW,

    #[graphql(name = "EN_BZ")]
    ENBZ,

    #[graphql(name = "EN_CA")]
    ENCA,

    #[graphql(name = "EN_CC")]
    ENCC,

    #[graphql(name = "EN_CH")]
    ENCH,

    #[graphql(name = "EN_CK")]
    ENCK,

    #[graphql(name = "EN_CM")]
    ENCM,

    #[graphql(name = "EN_CX")]
    ENCX,

    #[graphql(name = "EN_CY")]
    ENCY,

    #[graphql(name = "EN_DE")]
    ENDE,

    #[graphql(name = "EN_DG")]
    ENDG,

    #[graphql(name = "EN_DK")]
    ENDK,

    #[graphql(name = "EN_DM")]
    ENDM,

    #[graphql(name = "EN_ER")]
    ENER,

    #[graphql(name = "EN_FI")]
    ENFI,

    #[graphql(name = "EN_FJ")]
    ENFJ,

    #[graphql(name = "EN_FK")]
    ENFK,

    #[graphql(name = "EN_FM")]
    ENFM,

    #[graphql(name = "EN_GB")]
    ENGB,

    #[graphql(name = "EN_GD")]
    ENGD,

    #[graphql(name = "EN_GG")]
    ENGG,

    #[graphql(name = "EN_GH")]
    ENGH,

    #[graphql(name = "EN_GI")]
    ENGI,

    #[graphql(name = "EN_GM")]
    ENGM,

    #[graphql(name = "EN_GU")]
    ENGU,

    #[graphql(name = "EN_GY")]
    ENGY,

    #[graphql(name = "EN_HK")]
    ENHK,

    #[graphql(name = "EN_IE")]
    ENIE,

    #[graphql(name = "EN_IL")]
    ENIL,

    #[graphql(name = "EN_IM")]
    ENIM,

    #[graphql(name = "EN_IN")]
    ENIN,

    #[graphql(name = "EN_IO")]
    ENIO,

    #[graphql(name = "EN_JE")]
    ENJE,

    #[graphql(name = "EN_JM")]
    ENJM,

    #[graphql(name = "EN_KE")]
    ENKE,

    #[graphql(name = "EN_KI")]
    ENKI,

    #[graphql(name = "EN_KN")]
    ENKN,

    #[graphql(name = "EN_KY")]
    ENKY,

    #[graphql(name = "EN_LC")]
    ENLC,

    #[graphql(name = "EN_LR")]
    ENLR,

    #[graphql(name = "EN_LS")]
    ENLS,

    #[graphql(name = "EN_MG")]
    ENMG,

    #[graphql(name = "EN_MH")]
    ENMH,

    #[graphql(name = "EN_MO")]
    ENMO,

    #[graphql(name = "EN_MP")]
    ENMP,

    #[graphql(name = "EN_MS")]
    ENMS,

    #[graphql(name = "EN_MT")]
    ENMT,

    #[graphql(name = "EN_MU")]
    ENMU,

    #[graphql(name = "EN_MW")]
    ENMW,

    #[graphql(name = "EN_MY")]
    ENMY,

    #[graphql(name = "EN_NA")]
    ENNA,

    #[graphql(name = "EN_NF")]
    ENNF,

    #[graphql(name = "EN_NG")]
    ENNG,

    #[graphql(name = "EN_NL")]
    ENNL,

    #[graphql(name = "EN_NR")]
    ENNR,

    #[graphql(name = "EN_NU")]
    ENNU,

    #[graphql(name = "EN_NZ")]
    ENNZ,

    #[graphql(name = "EN_PG")]
    ENPG,

    #[graphql(name = "EN_PH")]
    ENPH,

    #[graphql(name = "EN_PK")]
    ENPK,

    #[graphql(name = "EN_PN")]
    ENPN,

    #[graphql(name = "EN_PR")]
    ENPR,

    #[graphql(name = "EN_PW")]
    ENPW,

    #[graphql(name = "EN_RW")]
    ENRW,

    #[graphql(name = "EN_SB")]
    ENSB,

    #[graphql(name = "EN_SC")]
    ENSC,

    #[graphql(name = "EN_SD")]
    ENSD,

    #[graphql(name = "EN_SE")]
    ENSE,

    #[graphql(name = "EN_SG")]
    ENSG,

    #[graphql(name = "EN_SH")]
    ENSH,

    #[graphql(name = "EN_SI")]
    ENSI,

    #[graphql(name = "EN_SL")]
    ENSL,

    #[graphql(name = "EN_SS")]
    ENSS,

    #[graphql(name = "EN_SX")]
    ENSX,

    #[graphql(name = "EN_SZ")]
    ENSZ,

    #[graphql(name = "EN_TC")]
    ENTC,

    #[graphql(name = "EN_TK")]
    ENTK,

    #[graphql(name = "EN_TO")]
    ENTO,

    #[graphql(name = "EN_TT")]
    ENTT,

    #[graphql(name = "EN_TV")]
    ENTV,

    #[graphql(name = "EN_TZ")]
    ENTZ,

    #[graphql(name = "EN_UG")]
    ENUG,

    #[graphql(name = "EN_UM")]
    ENUM,

    #[graphql(name = "EN_US")]
    ENUS,

    #[graphql(name = "EN_VC")]
    ENVC,

    #[graphql(name = "EN_VG")]
    ENVG,

    #[graphql(name = "EN_VI")]
    ENVI,

    #[graphql(name = "EN_VU")]
    ENVU,

    #[graphql(name = "EN_WS")]
    ENWS,

    #[graphql(name = "EN_ZA")]
    ENZA,

    #[graphql(name = "EN_ZM")]
    ENZM,

    #[graphql(name = "EN_ZW")]
    ENZW,

    #[graphql(name = "EO")]
    EO,

    #[graphql(name = "ES")]
    ES,

    #[graphql(name = "ES_AR")]
    ESAR,

    #[graphql(name = "ES_BO")]
    ESBO,

    #[graphql(name = "ES_BR")]
    ESBR,

    #[graphql(name = "ES_BZ")]
    ESBZ,

    #[graphql(name = "ES_CL")]
    ESCL,

    #[graphql(name = "ES_CO")]
    ESCO,

    #[graphql(name = "ES_CR")]
    ESCR,

    #[graphql(name = "ES_CU")]
    ESCU,

    #[graphql(name = "ES_DO")]
    ESDO,

    #[graphql(name = "ES_EA")]
    ESEA,

    #[graphql(name = "ES_EC")]
    ESEC,

    #[graphql(name = "ES_ES")]
    ESES,

    #[graphql(name = "ES_GQ")]
    ESGQ,

    #[graphql(name = "ES_GT")]
    ESGT,

    #[graphql(name = "ES_HN")]
    ESHN,

    #[graphql(name = "ES_IC")]
    ESIC,

    #[graphql(name = "ES_MX")]
    ESMX,

    #[graphql(name = "ES_NI")]
    ESNI,

    #[graphql(name = "ES_PA")]
    ESPA,

    #[graphql(name = "ES_PE")]
    ESPE,

    #[graphql(name = "ES_PH")]
    ESPH,

    #[graphql(name = "ES_PR")]
    ESPR,

    #[graphql(name = "ES_PY")]
    ESPY,

    #[graphql(name = "ES_SV")]
    ESSV,

    #[graphql(name = "ES_US")]
    ESUS,

    #[graphql(name = "ES_UY")]
    ESUY,

    #[graphql(name = "ES_VE")]
    ESVE,

    #[graphql(name = "ET")]
    ET,

    #[graphql(name = "ET_EE")]
    ETEE,

    #[graphql(name = "EU")]
    EU,

    #[graphql(name = "EU_ES")]
    EUES,

    #[graphql(name = "EWO")]
    EWO,

    #[graphql(name = "EWO_CM")]
    EWOCM,

    #[graphql(name = "FA")]
    FA,

    #[graphql(name = "FA_AF")]
    FAAF,

    #[graphql(name = "FA_IR")]
    FAIR,

    #[graphql(name = "FF")]
    FF,

    #[graphql(name = "FF_ADLM")]
    FFADLM,

    #[graphql(name = "FF_ADLM_BF")]
    FFADLMBF,

    #[graphql(name = "FF_ADLM_CM")]
    FFADLMCM,

    #[graphql(name = "FF_ADLM_GH")]
    FFADLMGH,

    #[graphql(name = "FF_ADLM_GM")]
    FFADLMGM,

    #[graphql(name = "FF_ADLM_GN")]
    FFADLMGN,

    #[graphql(name = "FF_ADLM_GW")]
    FFADLMGW,

    #[graphql(name = "FF_ADLM_LR")]
    FFADLMLR,

    #[graphql(name = "FF_ADLM_MR")]
    FFADLMMR,

    #[graphql(name = "FF_ADLM_NE")]
    FFADLMNE,

    #[graphql(name = "FF_ADLM_NG")]
    FFADLMNG,

    #[graphql(name = "FF_ADLM_SL")]
    FFADLMSL,

    #[graphql(name = "FF_ADLM_SN")]
    FFADLMSN,

    #[graphql(name = "FF_LATN")]
    FFLATN,

    #[graphql(name = "FF_LATN_BF")]
    FFLATNBF,

    #[graphql(name = "FF_LATN_CM")]
    FFLATNCM,

    #[graphql(name = "FF_LATN_GH")]
    FFLATNGH,

    #[graphql(name = "FF_LATN_GM")]
    FFLATNGM,

    #[graphql(name = "FF_LATN_GN")]
    FFLATNGN,

    #[graphql(name = "FF_LATN_GW")]
    FFLATNGW,

    #[graphql(name = "FF_LATN_LR")]
    FFLATNLR,

    #[graphql(name = "FF_LATN_MR")]
    FFLATNMR,

    #[graphql(name = "FF_LATN_NE")]
    FFLATNNE,

    #[graphql(name = "FF_LATN_NG")]
    FFLATNNG,

    #[graphql(name = "FF_LATN_SL")]
    FFLATNSL,

    #[graphql(name = "FF_LATN_SN")]
    FFLATNSN,

    #[graphql(name = "FI")]
    FI,

    #[graphql(name = "FI_FI")]
    FIFI,

    #[graphql(name = "FIL")]
    FIL,

    #[graphql(name = "FIL_PH")]
    FILPH,

    #[graphql(name = "FO")]
    FO,

    #[graphql(name = "FO_DK")]
    FODK,

    #[graphql(name = "FO_FO")]
    FOFO,

    #[graphql(name = "FR")]
    FR,

    #[graphql(name = "FR_BE")]
    FRBE,

    #[graphql(name = "FR_BF")]
    FRBF,

    #[graphql(name = "FR_BI")]
    FRBI,

    #[graphql(name = "FR_BJ")]
    FRBJ,

    #[graphql(name = "FR_BL")]
    FRBL,

    #[graphql(name = "FR_CA")]
    FRCA,

    #[graphql(name = "FR_CD")]
    FRCD,

    #[graphql(name = "FR_CF")]
    FRCF,

    #[graphql(name = "FR_CG")]
    FRCG,

    #[graphql(name = "FR_CH")]
    FRCH,

    #[graphql(name = "FR_CI")]
    FRCI,

    #[graphql(name = "FR_CM")]
    FRCM,

    #[graphql(name = "FR_DJ")]
    FRDJ,

    #[graphql(name = "FR_DZ")]
    FRDZ,

    #[graphql(name = "FR_FR")]
    FRFR,

    #[graphql(name = "FR_GA")]
    FRGA,

    #[graphql(name = "FR_GF")]
    FRGF,

    #[graphql(name = "FR_GN")]
    FRGN,

    #[graphql(name = "FR_GP")]
    FRGP,

    #[graphql(name = "FR_GQ")]
    FRGQ,

    #[graphql(name = "FR_HT")]
    FRHT,

    #[graphql(name = "FR_KM")]
    FRKM,

    #[graphql(name = "FR_LU")]
    FRLU,

    #[graphql(name = "FR_MA")]
    FRMA,

    #[graphql(name = "FR_MC")]
    FRMC,

    #[graphql(name = "FR_MF")]
    FRMF,

    #[graphql(name = "FR_MG")]
    FRMG,

    #[graphql(name = "FR_ML")]
    FRML,

    #[graphql(name = "FR_MQ")]
    FRMQ,

    #[graphql(name = "FR_MR")]
    FRMR,

    #[graphql(name = "FR_MU")]
    FRMU,

    #[graphql(name = "FR_NC")]
    FRNC,

    #[graphql(name = "FR_NE")]
    FRNE,

    #[graphql(name = "FR_PF")]
    FRPF,

    #[graphql(name = "FR_PM")]
    FRPM,

    #[graphql(name = "FR_RE")]
    FRRE,

    #[graphql(name = "FR_RW")]
    FRRW,

    #[graphql(name = "FR_SC")]
    FRSC,

    #[graphql(name = "FR_SN")]
    FRSN,

    #[graphql(name = "FR_SY")]
    FRSY,

    #[graphql(name = "FR_TD")]
    FRTD,

    #[graphql(name = "FR_TG")]
    FRTG,

    #[graphql(name = "FR_TN")]
    FRTN,

    #[graphql(name = "FR_VU")]
    FRVU,

    #[graphql(name = "FR_WF")]
    FRWF,

    #[graphql(name = "FR_YT")]
    FRYT,

    #[graphql(name = "FUR")]
    FUR,

    #[graphql(name = "FUR_IT")]
    FURIT,

    #[graphql(name = "FY")]
    FY,

    #[graphql(name = "FY_NL")]
    FYNL,

    #[graphql(name = "GA")]
    GA,

    #[graphql(name = "GA_GB")]
    GAGB,

    #[graphql(name = "GA_IE")]
    GAIE,

    #[graphql(name = "GD")]
    GD,

    #[graphql(name = "GD_GB")]
    GDGB,

    #[graphql(name = "GL")]
    GL,

    #[graphql(name = "GL_ES")]
    GLES,

    #[graphql(name = "GSW")]
    GSW,

    #[graphql(name = "GSW_CH")]
    GSWCH,

    #[graphql(name = "GSW_FR")]
    GSWFR,

    #[graphql(name = "GSW_LI")]
    GSWLI,

    #[graphql(name = "GU")]
    GU,

    #[graphql(name = "GU_IN")]
    GUIN,

    #[graphql(name = "GUZ")]
    GUZ,

    #[graphql(name = "GUZ_KE")]
    GUZKE,

    #[graphql(name = "GV")]
    GV,

    #[graphql(name = "GV_IM")]
    GVIM,

    #[graphql(name = "HA")]
    HA,

    #[graphql(name = "HA_GH")]
    HAGH,

    #[graphql(name = "HA_NE")]
    HANE,

    #[graphql(name = "HA_NG")]
    HANG,

    #[graphql(name = "HAW")]
    HAW,

    #[graphql(name = "HAW_US")]
    HAWUS,

    #[graphql(name = "HE")]
    HE,

    #[graphql(name = "HE_IL")]
    HEIL,

    #[graphql(name = "HI")]
    HI,

    #[graphql(name = "HI_IN")]
    HIIN,

    #[graphql(name = "HR")]
    HR,

    #[graphql(name = "HR_BA")]
    HRBA,

    #[graphql(name = "HR_HR")]
    HRHR,

    #[graphql(name = "HSB")]
    HSB,

    #[graphql(name = "HSB_DE")]
    HSBDE,

    #[graphql(name = "HU")]
    HU,

    #[graphql(name = "HU_HU")]
    HUHU,

    #[graphql(name = "HY")]
    HY,

    #[graphql(name = "HY_AM")]
    HYAM,

    #[graphql(name = "IA")]
    IA,

    #[graphql(name = "ID")]
    ID,

    #[graphql(name = "ID_ID")]
    IDID,

    #[graphql(name = "IG")]
    IG,

    #[graphql(name = "IG_NG")]
    IGNG,

    #[graphql(name = "II")]
    II,

    #[graphql(name = "II_CN")]
    IICN,

    #[graphql(name = "IS")]
    IS,

    #[graphql(name = "IS_IS")]
    ISIS,

    #[graphql(name = "IT")]
    IT,

    #[graphql(name = "IT_CH")]
    ITCH,

    #[graphql(name = "IT_IT")]
    ITIT,

    #[graphql(name = "IT_SM")]
    ITSM,

    #[graphql(name = "IT_VA")]
    ITVA,

    #[graphql(name = "JA")]
    JA,

    #[graphql(name = "JA_JP")]
    JAJP,

    #[graphql(name = "JGO")]
    JGO,

    #[graphql(name = "JGO_CM")]
    JGOCM,

    #[graphql(name = "JMC")]
    JMC,

    #[graphql(name = "JMC_TZ")]
    JMCTZ,

    #[graphql(name = "JV")]
    JV,

    #[graphql(name = "JV_ID")]
    JVID,

    #[graphql(name = "KA")]
    KA,

    #[graphql(name = "KA_GE")]
    KAGE,

    #[graphql(name = "KAB")]
    KAB,

    #[graphql(name = "KAB_DZ")]
    KABDZ,

    #[graphql(name = "KAM")]
    KAM,

    #[graphql(name = "KAM_KE")]
    KAMKE,

    #[graphql(name = "KDE")]
    KDE,

    #[graphql(name = "KDE_TZ")]
    KDETZ,

    #[graphql(name = "KEA")]
    KEA,

    #[graphql(name = "KEA_CV")]
    KEACV,

    #[graphql(name = "KHQ")]
    KHQ,

    #[graphql(name = "KHQ_ML")]
    KHQML,

    #[graphql(name = "KI")]
    KI,

    #[graphql(name = "KI_KE")]
    KIKE,

    #[graphql(name = "KK")]
    KK,

    #[graphql(name = "KK_KZ")]
    KKKZ,

    #[graphql(name = "KKJ")]
    KKJ,

    #[graphql(name = "KKJ_CM")]
    KKJCM,

    #[graphql(name = "KL")]
    KL,

    #[graphql(name = "KL_GL")]
    KLGL,

    #[graphql(name = "KLN")]
    KLN,

    #[graphql(name = "KLN_KE")]
    KLNKE,

    #[graphql(name = "KM")]
    KM,

    #[graphql(name = "KM_KH")]
    KMKH,

    #[graphql(name = "KN")]
    KN,

    #[graphql(name = "KN_IN")]
    KNIN,

    #[graphql(name = "KO")]
    KO,

    #[graphql(name = "KO_KP")]
    KOKP,

    #[graphql(name = "KO_KR")]
    KOKR,

    #[graphql(name = "KOK")]
    KOK,

    #[graphql(name = "KOK_IN")]
    KOKIN,

    #[graphql(name = "KS")]
    KS,

    #[graphql(name = "KS_ARAB")]
    KSARAB,

    #[graphql(name = "KS_ARAB_IN")]
    KSARABIN,

    #[graphql(name = "KSB")]
    KSB,

    #[graphql(name = "KSB_TZ")]
    KSBTZ,

    #[graphql(name = "KSF")]
    KSF,

    #[graphql(name = "KSF_CM")]
    KSFCM,

    #[graphql(name = "KSH")]
    KSH,

    #[graphql(name = "KSH_DE")]
    KSHDE,

    #[graphql(name = "KU")]
    KU,

    #[graphql(name = "KU_TR")]
    KUTR,

    #[graphql(name = "KW")]
    KW,

    #[graphql(name = "KW_GB")]
    KWGB,

    #[graphql(name = "KY")]
    KY,

    #[graphql(name = "KY_KG")]
    KYKG,

    #[graphql(name = "LAG")]
    LAG,

    #[graphql(name = "LAG_TZ")]
    LAGTZ,

    #[graphql(name = "LB")]
    LB,

    #[graphql(name = "LB_LU")]
    LBLU,

    #[graphql(name = "LG")]
    LG,

    #[graphql(name = "LG_UG")]
    LGUG,

    #[graphql(name = "LKT")]
    LKT,

    #[graphql(name = "LKT_US")]
    LKTUS,

    #[graphql(name = "LN")]
    LN,

    #[graphql(name = "LN_AO")]
    LNAO,

    #[graphql(name = "LN_CD")]
    LNCD,

    #[graphql(name = "LN_CF")]
    LNCF,

    #[graphql(name = "LN_CG")]
    LNCG,

    #[graphql(name = "LO")]
    LO,

    #[graphql(name = "LO_LA")]
    LOLA,

    #[graphql(name = "LRC")]
    LRC,

    #[graphql(name = "LRC_IQ")]
    LRCIQ,

    #[graphql(name = "LRC_IR")]
    LRCIR,

    #[graphql(name = "LT")]
    LT,

    #[graphql(name = "LT_LT")]
    LTLT,

    #[graphql(name = "LU")]
    LU,

    #[graphql(name = "LU_CD")]
    LUCD,

    #[graphql(name = "LUO")]
    LUO,

    #[graphql(name = "LUO_KE")]
    LUOKE,

    #[graphql(name = "LUY")]
    LUY,

    #[graphql(name = "LUY_KE")]
    LUYKE,

    #[graphql(name = "LV")]
    LV,

    #[graphql(name = "LV_LV")]
    LVLV,

    #[graphql(name = "MAI")]
    MAI,

    #[graphql(name = "MAI_IN")]
    MAIIN,

    #[graphql(name = "MAS")]
    MAS,

    #[graphql(name = "MAS_KE")]
    MASKE,

    #[graphql(name = "MAS_TZ")]
    MASTZ,

    #[graphql(name = "MER")]
    MER,

    #[graphql(name = "MER_KE")]
    MERKE,

    #[graphql(name = "MFE")]
    MFE,

    #[graphql(name = "MFE_MU")]
    MFEMU,

    #[graphql(name = "MG")]
    MG,

    #[graphql(name = "MG_MG")]
    MGMG,

    #[graphql(name = "MGH")]
    MGH,

    #[graphql(name = "MGH_MZ")]
    MGHMZ,

    #[graphql(name = "MGO")]
    MGO,

    #[graphql(name = "MGO_CM")]
    MGOCM,

    #[graphql(name = "MI")]
    MI,

    #[graphql(name = "MI_NZ")]
    MINZ,

    #[graphql(name = "MK")]
    MK,

    #[graphql(name = "MK_MK")]
    MKMK,

    #[graphql(name = "ML")]
    ML,

    #[graphql(name = "ML_IN")]
    MLIN,

    #[graphql(name = "MN")]
    MN,

    #[graphql(name = "MN_MN")]
    MNMN,

    #[graphql(name = "MNI")]
    MNI,

    #[graphql(name = "MNI_BENG")]
    MNIBENG,

    #[graphql(name = "MNI_BENG_IN")]
    MNIBENGIN,

    #[graphql(name = "MR")]
    MR,

    #[graphql(name = "MR_IN")]
    MRIN,

    #[graphql(name = "MS")]
    MS,

    #[graphql(name = "MS_BN")]
    MSBN,

    #[graphql(name = "MS_ID")]
    MSID,

    #[graphql(name = "MS_MY")]
    MSMY,

    #[graphql(name = "MS_SG")]
    MSSG,

    #[graphql(name = "MT")]
    MT,

    #[graphql(name = "MT_MT")]
    MTMT,

    #[graphql(name = "MUA")]
    MUA,

    #[graphql(name = "MUA_CM")]
    MUACM,

    #[graphql(name = "MY")]
    MY,

    #[graphql(name = "MY_MM")]
    MYMM,

    #[graphql(name = "MZN")]
    MZN,

    #[graphql(name = "MZN_IR")]
    MZNIR,

    #[graphql(name = "NAQ")]
    NAQ,

    #[graphql(name = "NAQ_NA")]
    NAQNA,

    #[graphql(name = "NB")]
    NB,

    #[graphql(name = "NB_NO")]
    NBNO,

    #[graphql(name = "NB_SJ")]
    NBSJ,

    #[graphql(name = "ND")]
    ND,

    #[graphql(name = "ND_ZW")]
    NDZW,

    #[graphql(name = "NDS")]
    NDS,

    #[graphql(name = "NDS_DE")]
    NDSDE,

    #[graphql(name = "NDS_NL")]
    NDSNL,

    #[graphql(name = "NE")]
    NE,

    #[graphql(name = "NE_IN")]
    NEIN,

    #[graphql(name = "NE_NP")]
    NENP,

    #[graphql(name = "NL")]
    NL,

    #[graphql(name = "NL_AW")]
    NLAW,

    #[graphql(name = "NL_BE")]
    NLBE,

    #[graphql(name = "NL_BQ")]
    NLBQ,

    #[graphql(name = "NL_CW")]
    NLCW,

    #[graphql(name = "NL_NL")]
    NLNL,

    #[graphql(name = "NL_SR")]
    NLSR,

    #[graphql(name = "NL_SX")]
    NLSX,

    #[graphql(name = "NMG")]
    NMG,

    #[graphql(name = "NMG_CM")]
    NMGCM,

    #[graphql(name = "NN")]
    NN,

    #[graphql(name = "NN_NO")]
    NNNO,

    #[graphql(name = "NNH")]
    NNH,

    #[graphql(name = "NNH_CM")]
    NNHCM,

    #[graphql(name = "NUS")]
    NUS,

    #[graphql(name = "NUS_SS")]
    NUSSS,

    #[graphql(name = "NYN")]
    NYN,

    #[graphql(name = "NYN_UG")]
    NYNUG,

    #[graphql(name = "OM")]
    OM,

    #[graphql(name = "OM_ET")]
    OMET,

    #[graphql(name = "OM_KE")]
    OMKE,

    #[graphql(name = "OR")]
    OR,

    #[graphql(name = "OR_IN")]
    ORIN,

    #[graphql(name = "OS")]
    OS,

    #[graphql(name = "OS_GE")]
    OSGE,

    #[graphql(name = "OS_RU")]
    OSRU,

    #[graphql(name = "PA")]
    PA,

    #[graphql(name = "PA_ARAB")]
    PAARAB,

    #[graphql(name = "PA_ARAB_PK")]
    PAARABPK,

    #[graphql(name = "PA_GURU")]
    PAGURU,

    #[graphql(name = "PA_GURU_IN")]
    PAGURUIN,

    #[graphql(name = "PCM")]
    PCM,

    #[graphql(name = "PCM_NG")]
    PCMNG,

    #[graphql(name = "PL")]
    PL,

    #[graphql(name = "PL_PL")]
    PLPL,

    #[graphql(name = "PRG")]
    PRG,

    #[graphql(name = "PS")]
    PS,

    #[graphql(name = "PS_AF")]
    PSAF,

    #[graphql(name = "PS_PK")]
    PSPK,

    #[graphql(name = "PT")]
    PT,

    #[graphql(name = "PT_AO")]
    PTAO,

    #[graphql(name = "PT_BR")]
    PTBR,

    #[graphql(name = "PT_CH")]
    PTCH,

    #[graphql(name = "PT_CV")]
    PTCV,

    #[graphql(name = "PT_GQ")]
    PTGQ,

    #[graphql(name = "PT_GW")]
    PTGW,

    #[graphql(name = "PT_LU")]
    PTLU,

    #[graphql(name = "PT_MO")]
    PTMO,

    #[graphql(name = "PT_MZ")]
    PTMZ,

    #[graphql(name = "PT_PT")]
    PTPT,

    #[graphql(name = "PT_ST")]
    PTST,

    #[graphql(name = "PT_TL")]
    PTTL,

    #[graphql(name = "QU")]
    QU,

    #[graphql(name = "QU_BO")]
    QUBO,

    #[graphql(name = "QU_EC")]
    QUEC,

    #[graphql(name = "QU_PE")]
    QUPE,

    #[graphql(name = "RM")]
    RM,

    #[graphql(name = "RM_CH")]
    RMCH,

    #[graphql(name = "RN")]
    RN,

    #[graphql(name = "RN_BI")]
    RNBI,

    #[graphql(name = "RO")]
    RO,

    #[graphql(name = "RO_MD")]
    ROMD,

    #[graphql(name = "RO_RO")]
    RORO,

    #[graphql(name = "ROF")]
    ROF,

    #[graphql(name = "ROF_TZ")]
    ROFTZ,

    #[graphql(name = "RU")]
    RU,

    #[graphql(name = "RU_BY")]
    RUBY,

    #[graphql(name = "RU_KG")]
    RUKG,

    #[graphql(name = "RU_KZ")]
    RUKZ,

    #[graphql(name = "RU_MD")]
    RUMD,

    #[graphql(name = "RU_RU")]
    RURU,

    #[graphql(name = "RU_UA")]
    RUUA,

    #[graphql(name = "RW")]
    RW,

    #[graphql(name = "RW_RW")]
    RWRW,

    #[graphql(name = "RWK")]
    RWK,

    #[graphql(name = "RWK_TZ")]
    RWKTZ,

    #[graphql(name = "SAH")]
    SAH,

    #[graphql(name = "SAH_RU")]
    SAHRU,

    #[graphql(name = "SAQ")]
    SAQ,

    #[graphql(name = "SAQ_KE")]
    SAQKE,

    #[graphql(name = "SAT")]
    SAT,

    #[graphql(name = "SAT_OLCK")]
    SATOLCK,

    #[graphql(name = "SAT_OLCK_IN")]
    SATOLCKIN,

    #[graphql(name = "SBP")]
    SBP,

    #[graphql(name = "SBP_TZ")]
    SBPTZ,

    #[graphql(name = "SD")]
    SD,

    #[graphql(name = "SD_ARAB")]
    SDARAB,

    #[graphql(name = "SD_ARAB_PK")]
    SDARABPK,

    #[graphql(name = "SD_DEVA")]
    SDDEVA,

    #[graphql(name = "SD_DEVA_IN")]
    SDDEVAIN,

    #[graphql(name = "SE")]
    SE,

    #[graphql(name = "SE_FI")]
    SEFI,

    #[graphql(name = "SE_NO")]
    SENO,

    #[graphql(name = "SE_SE")]
    SESE,

    #[graphql(name = "SEH")]
    SEH,

    #[graphql(name = "SEH_MZ")]
    SEHMZ,

    #[graphql(name = "SES")]
    SES,

    #[graphql(name = "SES_ML")]
    SESML,

    #[graphql(name = "SG")]
    SG,

    #[graphql(name = "SG_CF")]
    SGCF,

    #[graphql(name = "SHI")]
    SHI,

    #[graphql(name = "SHI_LATN")]
    SHILATN,

    #[graphql(name = "SHI_LATN_MA")]
    SHILATNMA,

    #[graphql(name = "SHI_TFNG")]
    SHITFNG,

    #[graphql(name = "SHI_TFNG_MA")]
    SHITFNGMA,

    #[graphql(name = "SI")]
    SI,

    #[graphql(name = "SI_LK")]
    SILK,

    #[graphql(name = "SK")]
    SK,

    #[graphql(name = "SK_SK")]
    SKSK,

    #[graphql(name = "SL")]
    SL,

    #[graphql(name = "SL_SI")]
    SLSI,

    #[graphql(name = "SMN")]
    SMN,

    #[graphql(name = "SMN_FI")]
    SMNFI,

    #[graphql(name = "SN")]
    SN,

    #[graphql(name = "SN_ZW")]
    SNZW,

    #[graphql(name = "SO")]
    SO,

    #[graphql(name = "SO_DJ")]
    SODJ,

    #[graphql(name = "SO_ET")]
    SOET,

    #[graphql(name = "SO_KE")]
    SOKE,

    #[graphql(name = "SO_SO")]
    SOSO,

    #[graphql(name = "SQ")]
    SQ,

    #[graphql(name = "SQ_AL")]
    SQAL,

    #[graphql(name = "SQ_MK")]
    SQMK,

    #[graphql(name = "SQ_XK")]
    SQXK,

    #[graphql(name = "SR")]
    SR,

    #[graphql(name = "SR_CYRL")]
    SRCYRL,

    #[graphql(name = "SR_CYRL_BA")]
    SRCYRLBA,

    #[graphql(name = "SR_CYRL_ME")]
    SRCYRLME,

    #[graphql(name = "SR_CYRL_RS")]
    SRCYRLRS,

    #[graphql(name = "SR_CYRL_XK")]
    SRCYRLXK,

    #[graphql(name = "SR_LATN")]
    SRLATN,

    #[graphql(name = "SR_LATN_BA")]
    SRLATNBA,

    #[graphql(name = "SR_LATN_ME")]
    SRLATNME,

    #[graphql(name = "SR_LATN_RS")]
    SRLATNRS,

    #[graphql(name = "SR_LATN_XK")]
    SRLATNXK,

    #[graphql(name = "SU")]
    SU,

    #[graphql(name = "SU_LATN")]
    SULATN,

    #[graphql(name = "SU_LATN_ID")]
    SULATNID,

    #[graphql(name = "SV")]
    SV,

    #[graphql(name = "SV_AX")]
    SVAX,

    #[graphql(name = "SV_FI")]
    SVFI,

    #[graphql(name = "SV_SE")]
    SVSE,

    #[graphql(name = "SW")]
    SW,

    #[graphql(name = "SW_CD")]
    SWCD,

    #[graphql(name = "SW_KE")]
    SWKE,

    #[graphql(name = "SW_TZ")]
    SWTZ,

    #[graphql(name = "SW_UG")]
    SWUG,

    #[graphql(name = "TA")]
    TA,

    #[graphql(name = "TA_IN")]
    TAIN,

    #[graphql(name = "TA_LK")]
    TALK,

    #[graphql(name = "TA_MY")]
    TAMY,

    #[graphql(name = "TA_SG")]
    TASG,

    #[graphql(name = "TE")]
    TE,

    #[graphql(name = "TE_IN")]
    TEIN,

    #[graphql(name = "TEO")]
    TEO,

    #[graphql(name = "TEO_KE")]
    TEOKE,

    #[graphql(name = "TEO_UG")]
    TEOUG,

    #[graphql(name = "TG")]
    TG,

    #[graphql(name = "TG_TJ")]
    TGTJ,

    #[graphql(name = "TH")]
    TH,

    #[graphql(name = "TH_TH")]
    THTH,

    #[graphql(name = "TI")]
    TI,

    #[graphql(name = "TI_ER")]
    TIER,

    #[graphql(name = "TI_ET")]
    TIET,

    #[graphql(name = "TK")]
    TK,

    #[graphql(name = "TK_TM")]
    TKTM,

    #[graphql(name = "TO")]
    TO,

    #[graphql(name = "TO_TO")]
    TOTO,

    #[graphql(name = "TR")]
    TR,

    #[graphql(name = "TR_CY")]
    TRCY,

    #[graphql(name = "TR_TR")]
    TRTR,

    #[graphql(name = "TT")]
    TT,

    #[graphql(name = "TT_RU")]
    TTRU,

    #[graphql(name = "TWQ")]
    TWQ,

    #[graphql(name = "TWQ_NE")]
    TWQNE,

    #[graphql(name = "TZM")]
    TZM,

    #[graphql(name = "TZM_MA")]
    TZMMA,

    #[graphql(name = "UG")]
    UG,

    #[graphql(name = "UG_CN")]
    UGCN,

    #[graphql(name = "UK")]
    UK,

    #[graphql(name = "UK_UA")]
    UKUA,

    #[graphql(name = "UR")]
    UR,

    #[graphql(name = "UR_IN")]
    URIN,

    #[graphql(name = "UR_PK")]
    URPK,

    #[graphql(name = "UZ")]
    UZ,

    #[graphql(name = "UZ_ARAB")]
    UZARAB,

    #[graphql(name = "UZ_ARAB_AF")]
    UZARABAF,

    #[graphql(name = "UZ_CYRL")]
    UZCYRL,

    #[graphql(name = "UZ_CYRL_UZ")]
    UZCYRLUZ,

    #[graphql(name = "UZ_LATN")]
    UZLATN,

    #[graphql(name = "UZ_LATN_UZ")]
    UZLATNUZ,

    #[graphql(name = "VAI")]
    VAI,

    #[graphql(name = "VAI_LATN")]
    VAILATN,

    #[graphql(name = "VAI_LATN_LR")]
    VAILATNLR,

    #[graphql(name = "VAI_VAII")]
    VAIVAII,

    #[graphql(name = "VAI_VAII_LR")]
    VAIVAIILR,

    #[graphql(name = "VI")]
    VI,

    #[graphql(name = "VI_VN")]
    VIVN,

    #[graphql(name = "VO")]
    VO,

    #[graphql(name = "VUN")]
    VUN,

    #[graphql(name = "VUN_TZ")]
    VUNTZ,

    #[graphql(name = "WAE")]
    WAE,

    #[graphql(name = "WAE_CH")]
    WAECH,

    #[graphql(name = "WO")]
    WO,

    #[graphql(name = "WO_SN")]
    WOSN,

    #[graphql(name = "XH")]
    XH,

    #[graphql(name = "XH_ZA")]
    XHZA,

    #[graphql(name = "XOG")]
    XOG,

    #[graphql(name = "XOG_UG")]
    XOGUG,

    #[graphql(name = "YAV")]
    YAV,

    #[graphql(name = "YAV_CM")]
    YAVCM,

    #[graphql(name = "YI")]
    YI,

    #[graphql(name = "YO")]
    YO,

    #[graphql(name = "YO_BJ")]
    YOBJ,

    #[graphql(name = "YO_NG")]
    YONG,

    #[graphql(name = "YUE")]
    YUE,

    #[graphql(name = "YUE_HANS")]
    YUEHANS,

    #[graphql(name = "YUE_HANS_CN")]
    YUEHANSCN,

    #[graphql(name = "YUE_HANT")]
    YUEHANT,

    #[graphql(name = "YUE_HANT_HK")]
    YUEHANTHK,

    #[graphql(name = "ZGH")]
    ZGH,

    #[graphql(name = "ZGH_MA")]
    ZGHMA,

    #[graphql(name = "ZH")]
    ZH,

    #[graphql(name = "ZH_HANS")]
    ZHHANS,

    #[graphql(name = "ZH_HANS_CN")]
    ZHHANSCN,

    #[graphql(name = "ZH_HANS_HK")]
    ZHHANSHK,

    #[graphql(name = "ZH_HANS_MO")]
    ZHHANSMO,

    #[graphql(name = "ZH_HANS_SG")]
    ZHHANSSG,

    #[graphql(name = "ZH_HANT")]
    ZHHANT,

    #[graphql(name = "ZH_HANT_HK")]
    ZHHANTHK,

    #[graphql(name = "ZH_HANT_MO")]
    ZHHANTMO,

    #[graphql(name = "ZH_HANT_TW")]
    ZHHANTTW,

    #[graphql(name = "ZU")]
    ZU,

    #[graphql(name = "ZU_ZA")]
    ZUZA,

}


/// Saleor `LanguageCodeEnum` value for a variant ('af-na').

pub fn language_code_value(v: &LanguageCodeEnum) -> &'static str {

    match v {

        LanguageCodeEnum::AF => "af",

        LanguageCodeEnum::AFNA => "af-na",

        LanguageCodeEnum::AFZA => "af-za",

        LanguageCodeEnum::AGQ => "agq",

        LanguageCodeEnum::AGQCM => "agq-cm",

        LanguageCodeEnum::AK => "ak",

        LanguageCodeEnum::AKGH => "ak-gh",

        LanguageCodeEnum::AM => "am",

        LanguageCodeEnum::AMET => "am-et",

        LanguageCodeEnum::AR => "ar",

        LanguageCodeEnum::ARAE => "ar-ae",

        LanguageCodeEnum::ARBH => "ar-bh",

        LanguageCodeEnum::ARDJ => "ar-dj",

        LanguageCodeEnum::ARDZ => "ar-dz",

        LanguageCodeEnum::AREG => "ar-eg",

        LanguageCodeEnum::AREH => "ar-eh",

        LanguageCodeEnum::ARER => "ar-er",

        LanguageCodeEnum::ARIL => "ar-il",

        LanguageCodeEnum::ARIQ => "ar-iq",

        LanguageCodeEnum::ARJO => "ar-jo",

        LanguageCodeEnum::ARKM => "ar-km",

        LanguageCodeEnum::ARKW => "ar-kw",

        LanguageCodeEnum::ARLB => "ar-lb",

        LanguageCodeEnum::ARLY => "ar-ly",

        LanguageCodeEnum::ARMA => "ar-ma",

        LanguageCodeEnum::ARMR => "ar-mr",

        LanguageCodeEnum::AROM => "ar-om",

        LanguageCodeEnum::ARPS => "ar-ps",

        LanguageCodeEnum::ARQA => "ar-qa",

        LanguageCodeEnum::ARSA => "ar-sa",

        LanguageCodeEnum::ARSD => "ar-sd",

        LanguageCodeEnum::ARSO => "ar-so",

        LanguageCodeEnum::ARSS => "ar-ss",

        LanguageCodeEnum::ARSY => "ar-sy",

        LanguageCodeEnum::ARTD => "ar-td",

        LanguageCodeEnum::ARTN => "ar-tn",

        LanguageCodeEnum::ARYE => "ar-ye",

        LanguageCodeEnum::AS => "as",

        LanguageCodeEnum::ASIN => "as-in",

        LanguageCodeEnum::ASA => "asa",

        LanguageCodeEnum::ASATZ => "asa-tz",

        LanguageCodeEnum::AST => "ast",

        LanguageCodeEnum::ASTES => "ast-es",

        LanguageCodeEnum::AZ => "az",

        LanguageCodeEnum::AZCYRL => "az-cyrl",

        LanguageCodeEnum::AZCYRLAZ => "az-cyrl-az",

        LanguageCodeEnum::AZLATN => "az-latn",

        LanguageCodeEnum::AZLATNAZ => "az-latn-az",

        LanguageCodeEnum::BAS => "bas",

        LanguageCodeEnum::BASCM => "bas-cm",

        LanguageCodeEnum::BE => "be",

        LanguageCodeEnum::BEBY => "be-by",

        LanguageCodeEnum::BEM => "bem",

        LanguageCodeEnum::BEMZM => "bem-zm",

        LanguageCodeEnum::BEZ => "bez",

        LanguageCodeEnum::BEZTZ => "bez-tz",

        LanguageCodeEnum::BG => "bg",

        LanguageCodeEnum::BGBG => "bg-bg",

        LanguageCodeEnum::BM => "bm",

        LanguageCodeEnum::BMML => "bm-ml",

        LanguageCodeEnum::BN => "bn",

        LanguageCodeEnum::BNBD => "bn-bd",

        LanguageCodeEnum::BNIN => "bn-in",

        LanguageCodeEnum::BO => "bo",

        LanguageCodeEnum::BOCN => "bo-cn",

        LanguageCodeEnum::BOIN => "bo-in",

        LanguageCodeEnum::BR => "br",

        LanguageCodeEnum::BRFR => "br-fr",

        LanguageCodeEnum::BRX => "brx",

        LanguageCodeEnum::BRXIN => "brx-in",

        LanguageCodeEnum::BS => "bs",

        LanguageCodeEnum::BSCYRL => "bs-cyrl",

        LanguageCodeEnum::BSCYRLBA => "bs-cyrl-ba",

        LanguageCodeEnum::BSLATN => "bs-latn",

        LanguageCodeEnum::BSLATNBA => "bs-latn-ba",

        LanguageCodeEnum::CA => "ca",

        LanguageCodeEnum::CAAD => "ca-ad",

        LanguageCodeEnum::CAES => "ca-es",

        LanguageCodeEnum::CAESVALENCIA => "ca-es-valencia",

        LanguageCodeEnum::CAFR => "ca-fr",

        LanguageCodeEnum::CAIT => "ca-it",

        LanguageCodeEnum::CCP => "ccp",

        LanguageCodeEnum::CCPBD => "ccp-bd",

        LanguageCodeEnum::CCPIN => "ccp-in",

        LanguageCodeEnum::CE => "ce",

        LanguageCodeEnum::CERU => "ce-ru",

        LanguageCodeEnum::CEB => "ceb",

        LanguageCodeEnum::CEBPH => "ceb-ph",

        LanguageCodeEnum::CGG => "cgg",

        LanguageCodeEnum::CGGUG => "cgg-ug",

        LanguageCodeEnum::CHR => "chr",

        LanguageCodeEnum::CHRUS => "chr-us",

        LanguageCodeEnum::CKB => "ckb",

        LanguageCodeEnum::CKBIQ => "ckb-iq",

        LanguageCodeEnum::CKBIR => "ckb-ir",

        LanguageCodeEnum::CS => "cs",

        LanguageCodeEnum::CSCZ => "cs-cz",

        LanguageCodeEnum::CU => "cu",

        LanguageCodeEnum::CURU => "cu-ru",

        LanguageCodeEnum::CY => "cy",

        LanguageCodeEnum::CYGB => "cy-gb",

        LanguageCodeEnum::DA => "da",

        LanguageCodeEnum::DADK => "da-dk",

        LanguageCodeEnum::DAGL => "da-gl",

        LanguageCodeEnum::DAV => "dav",

        LanguageCodeEnum::DAVKE => "dav-ke",

        LanguageCodeEnum::DE => "de",

        LanguageCodeEnum::DEAT => "de-at",

        LanguageCodeEnum::DEBE => "de-be",

        LanguageCodeEnum::DECH => "de-ch",

        LanguageCodeEnum::DEDE => "de-de",

        LanguageCodeEnum::DEIT => "de-it",

        LanguageCodeEnum::DELI => "de-li",

        LanguageCodeEnum::DELU => "de-lu",

        LanguageCodeEnum::DJE => "dje",

        LanguageCodeEnum::DJENE => "dje-ne",

        LanguageCodeEnum::DSB => "dsb",

        LanguageCodeEnum::DSBDE => "dsb-de",

        LanguageCodeEnum::DUA => "dua",

        LanguageCodeEnum::DUACM => "dua-cm",

        LanguageCodeEnum::DYO => "dyo",

        LanguageCodeEnum::DYOSN => "dyo-sn",

        LanguageCodeEnum::DZ => "dz",

        LanguageCodeEnum::DZBT => "dz-bt",

        LanguageCodeEnum::EBU => "ebu",

        LanguageCodeEnum::EBUKE => "ebu-ke",

        LanguageCodeEnum::EE => "ee",

        LanguageCodeEnum::EEGH => "ee-gh",

        LanguageCodeEnum::EETG => "ee-tg",

        LanguageCodeEnum::EL => "el",

        LanguageCodeEnum::ELCY => "el-cy",

        LanguageCodeEnum::ELGR => "el-gr",

        LanguageCodeEnum::EN => "en",

        LanguageCodeEnum::ENAE => "en-ae",

        LanguageCodeEnum::ENAG => "en-ag",

        LanguageCodeEnum::ENAI => "en-ai",

        LanguageCodeEnum::ENAS => "en-as",

        LanguageCodeEnum::ENAT => "en-at",

        LanguageCodeEnum::ENAU => "en-au",

        LanguageCodeEnum::ENBB => "en-bb",

        LanguageCodeEnum::ENBE => "en-be",

        LanguageCodeEnum::ENBI => "en-bi",

        LanguageCodeEnum::ENBM => "en-bm",

        LanguageCodeEnum::ENBS => "en-bs",

        LanguageCodeEnum::ENBW => "en-bw",

        LanguageCodeEnum::ENBZ => "en-bz",

        LanguageCodeEnum::ENCA => "en-ca",

        LanguageCodeEnum::ENCC => "en-cc",

        LanguageCodeEnum::ENCH => "en-ch",

        LanguageCodeEnum::ENCK => "en-ck",

        LanguageCodeEnum::ENCM => "en-cm",

        LanguageCodeEnum::ENCX => "en-cx",

        LanguageCodeEnum::ENCY => "en-cy",

        LanguageCodeEnum::ENDE => "en-de",

        LanguageCodeEnum::ENDG => "en-dg",

        LanguageCodeEnum::ENDK => "en-dk",

        LanguageCodeEnum::ENDM => "en-dm",

        LanguageCodeEnum::ENER => "en-er",

        LanguageCodeEnum::ENFI => "en-fi",

        LanguageCodeEnum::ENFJ => "en-fj",

        LanguageCodeEnum::ENFK => "en-fk",

        LanguageCodeEnum::ENFM => "en-fm",

        LanguageCodeEnum::ENGB => "en-gb",

        LanguageCodeEnum::ENGD => "en-gd",

        LanguageCodeEnum::ENGG => "en-gg",

        LanguageCodeEnum::ENGH => "en-gh",

        LanguageCodeEnum::ENGI => "en-gi",

        LanguageCodeEnum::ENGM => "en-gm",

        LanguageCodeEnum::ENGU => "en-gu",

        LanguageCodeEnum::ENGY => "en-gy",

        LanguageCodeEnum::ENHK => "en-hk",

        LanguageCodeEnum::ENIE => "en-ie",

        LanguageCodeEnum::ENIL => "en-il",

        LanguageCodeEnum::ENIM => "en-im",

        LanguageCodeEnum::ENIN => "en-in",

        LanguageCodeEnum::ENIO => "en-io",

        LanguageCodeEnum::ENJE => "en-je",

        LanguageCodeEnum::ENJM => "en-jm",

        LanguageCodeEnum::ENKE => "en-ke",

        LanguageCodeEnum::ENKI => "en-ki",

        LanguageCodeEnum::ENKN => "en-kn",

        LanguageCodeEnum::ENKY => "en-ky",

        LanguageCodeEnum::ENLC => "en-lc",

        LanguageCodeEnum::ENLR => "en-lr",

        LanguageCodeEnum::ENLS => "en-ls",

        LanguageCodeEnum::ENMG => "en-mg",

        LanguageCodeEnum::ENMH => "en-mh",

        LanguageCodeEnum::ENMO => "en-mo",

        LanguageCodeEnum::ENMP => "en-mp",

        LanguageCodeEnum::ENMS => "en-ms",

        LanguageCodeEnum::ENMT => "en-mt",

        LanguageCodeEnum::ENMU => "en-mu",

        LanguageCodeEnum::ENMW => "en-mw",

        LanguageCodeEnum::ENMY => "en-my",

        LanguageCodeEnum::ENNA => "en-na",

        LanguageCodeEnum::ENNF => "en-nf",

        LanguageCodeEnum::ENNG => "en-ng",

        LanguageCodeEnum::ENNL => "en-nl",

        LanguageCodeEnum::ENNR => "en-nr",

        LanguageCodeEnum::ENNU => "en-nu",

        LanguageCodeEnum::ENNZ => "en-nz",

        LanguageCodeEnum::ENPG => "en-pg",

        LanguageCodeEnum::ENPH => "en-ph",

        LanguageCodeEnum::ENPK => "en-pk",

        LanguageCodeEnum::ENPN => "en-pn",

        LanguageCodeEnum::ENPR => "en-pr",

        LanguageCodeEnum::ENPW => "en-pw",

        LanguageCodeEnum::ENRW => "en-rw",

        LanguageCodeEnum::ENSB => "en-sb",

        LanguageCodeEnum::ENSC => "en-sc",

        LanguageCodeEnum::ENSD => "en-sd",

        LanguageCodeEnum::ENSE => "en-se",

        LanguageCodeEnum::ENSG => "en-sg",

        LanguageCodeEnum::ENSH => "en-sh",

        LanguageCodeEnum::ENSI => "en-si",

        LanguageCodeEnum::ENSL => "en-sl",

        LanguageCodeEnum::ENSS => "en-ss",

        LanguageCodeEnum::ENSX => "en-sx",

        LanguageCodeEnum::ENSZ => "en-sz",

        LanguageCodeEnum::ENTC => "en-tc",

        LanguageCodeEnum::ENTK => "en-tk",

        LanguageCodeEnum::ENTO => "en-to",

        LanguageCodeEnum::ENTT => "en-tt",

        LanguageCodeEnum::ENTV => "en-tv",

        LanguageCodeEnum::ENTZ => "en-tz",

        LanguageCodeEnum::ENUG => "en-ug",

        LanguageCodeEnum::ENUM => "en-um",

        LanguageCodeEnum::ENUS => "en-us",

        LanguageCodeEnum::ENVC => "en-vc",

        LanguageCodeEnum::ENVG => "en-vg",

        LanguageCodeEnum::ENVI => "en-vi",

        LanguageCodeEnum::ENVU => "en-vu",

        LanguageCodeEnum::ENWS => "en-ws",

        LanguageCodeEnum::ENZA => "en-za",

        LanguageCodeEnum::ENZM => "en-zm",

        LanguageCodeEnum::ENZW => "en-zw",

        LanguageCodeEnum::EO => "eo",

        LanguageCodeEnum::ES => "es",

        LanguageCodeEnum::ESAR => "es-ar",

        LanguageCodeEnum::ESBO => "es-bo",

        LanguageCodeEnum::ESBR => "es-br",

        LanguageCodeEnum::ESBZ => "es-bz",

        LanguageCodeEnum::ESCL => "es-cl",

        LanguageCodeEnum::ESCO => "es-co",

        LanguageCodeEnum::ESCR => "es-cr",

        LanguageCodeEnum::ESCU => "es-cu",

        LanguageCodeEnum::ESDO => "es-do",

        LanguageCodeEnum::ESEA => "es-ea",

        LanguageCodeEnum::ESEC => "es-ec",

        LanguageCodeEnum::ESES => "es-es",

        LanguageCodeEnum::ESGQ => "es-gq",

        LanguageCodeEnum::ESGT => "es-gt",

        LanguageCodeEnum::ESHN => "es-hn",

        LanguageCodeEnum::ESIC => "es-ic",

        LanguageCodeEnum::ESMX => "es-mx",

        LanguageCodeEnum::ESNI => "es-ni",

        LanguageCodeEnum::ESPA => "es-pa",

        LanguageCodeEnum::ESPE => "es-pe",

        LanguageCodeEnum::ESPH => "es-ph",

        LanguageCodeEnum::ESPR => "es-pr",

        LanguageCodeEnum::ESPY => "es-py",

        LanguageCodeEnum::ESSV => "es-sv",

        LanguageCodeEnum::ESUS => "es-us",

        LanguageCodeEnum::ESUY => "es-uy",

        LanguageCodeEnum::ESVE => "es-ve",

        LanguageCodeEnum::ET => "et",

        LanguageCodeEnum::ETEE => "et-ee",

        LanguageCodeEnum::EU => "eu",

        LanguageCodeEnum::EUES => "eu-es",

        LanguageCodeEnum::EWO => "ewo",

        LanguageCodeEnum::EWOCM => "ewo-cm",

        LanguageCodeEnum::FA => "fa",

        LanguageCodeEnum::FAAF => "fa-af",

        LanguageCodeEnum::FAIR => "fa-ir",

        LanguageCodeEnum::FF => "ff",

        LanguageCodeEnum::FFADLM => "ff-adlm",

        LanguageCodeEnum::FFADLMBF => "ff-adlm-bf",

        LanguageCodeEnum::FFADLMCM => "ff-adlm-cm",

        LanguageCodeEnum::FFADLMGH => "ff-adlm-gh",

        LanguageCodeEnum::FFADLMGM => "ff-adlm-gm",

        LanguageCodeEnum::FFADLMGN => "ff-adlm-gn",

        LanguageCodeEnum::FFADLMGW => "ff-adlm-gw",

        LanguageCodeEnum::FFADLMLR => "ff-adlm-lr",

        LanguageCodeEnum::FFADLMMR => "ff-adlm-mr",

        LanguageCodeEnum::FFADLMNE => "ff-adlm-ne",

        LanguageCodeEnum::FFADLMNG => "ff-adlm-ng",

        LanguageCodeEnum::FFADLMSL => "ff-adlm-sl",

        LanguageCodeEnum::FFADLMSN => "ff-adlm-sn",

        LanguageCodeEnum::FFLATN => "ff-latn",

        LanguageCodeEnum::FFLATNBF => "ff-latn-bf",

        LanguageCodeEnum::FFLATNCM => "ff-latn-cm",

        LanguageCodeEnum::FFLATNGH => "ff-latn-gh",

        LanguageCodeEnum::FFLATNGM => "ff-latn-gm",

        LanguageCodeEnum::FFLATNGN => "ff-latn-gn",

        LanguageCodeEnum::FFLATNGW => "ff-latn-gw",

        LanguageCodeEnum::FFLATNLR => "ff-latn-lr",

        LanguageCodeEnum::FFLATNMR => "ff-latn-mr",

        LanguageCodeEnum::FFLATNNE => "ff-latn-ne",

        LanguageCodeEnum::FFLATNNG => "ff-latn-ng",

        LanguageCodeEnum::FFLATNSL => "ff-latn-sl",

        LanguageCodeEnum::FFLATNSN => "ff-latn-sn",

        LanguageCodeEnum::FI => "fi",

        LanguageCodeEnum::FIFI => "fi-fi",

        LanguageCodeEnum::FIL => "fil",

        LanguageCodeEnum::FILPH => "fil-ph",

        LanguageCodeEnum::FO => "fo",

        LanguageCodeEnum::FODK => "fo-dk",

        LanguageCodeEnum::FOFO => "fo-fo",

        LanguageCodeEnum::FR => "fr",

        LanguageCodeEnum::FRBE => "fr-be",

        LanguageCodeEnum::FRBF => "fr-bf",

        LanguageCodeEnum::FRBI => "fr-bi",

        LanguageCodeEnum::FRBJ => "fr-bj",

        LanguageCodeEnum::FRBL => "fr-bl",

        LanguageCodeEnum::FRCA => "fr-ca",

        LanguageCodeEnum::FRCD => "fr-cd",

        LanguageCodeEnum::FRCF => "fr-cf",

        LanguageCodeEnum::FRCG => "fr-cg",

        LanguageCodeEnum::FRCH => "fr-ch",

        LanguageCodeEnum::FRCI => "fr-ci",

        LanguageCodeEnum::FRCM => "fr-cm",

        LanguageCodeEnum::FRDJ => "fr-dj",

        LanguageCodeEnum::FRDZ => "fr-dz",

        LanguageCodeEnum::FRFR => "fr-fr",

        LanguageCodeEnum::FRGA => "fr-ga",

        LanguageCodeEnum::FRGF => "fr-gf",

        LanguageCodeEnum::FRGN => "fr-gn",

        LanguageCodeEnum::FRGP => "fr-gp",

        LanguageCodeEnum::FRGQ => "fr-gq",

        LanguageCodeEnum::FRHT => "fr-ht",

        LanguageCodeEnum::FRKM => "fr-km",

        LanguageCodeEnum::FRLU => "fr-lu",

        LanguageCodeEnum::FRMA => "fr-ma",

        LanguageCodeEnum::FRMC => "fr-mc",

        LanguageCodeEnum::FRMF => "fr-mf",

        LanguageCodeEnum::FRMG => "fr-mg",

        LanguageCodeEnum::FRML => "fr-ml",

        LanguageCodeEnum::FRMQ => "fr-mq",

        LanguageCodeEnum::FRMR => "fr-mr",

        LanguageCodeEnum::FRMU => "fr-mu",

        LanguageCodeEnum::FRNC => "fr-nc",

        LanguageCodeEnum::FRNE => "fr-ne",

        LanguageCodeEnum::FRPF => "fr-pf",

        LanguageCodeEnum::FRPM => "fr-pm",

        LanguageCodeEnum::FRRE => "fr-re",

        LanguageCodeEnum::FRRW => "fr-rw",

        LanguageCodeEnum::FRSC => "fr-sc",

        LanguageCodeEnum::FRSN => "fr-sn",

        LanguageCodeEnum::FRSY => "fr-sy",

        LanguageCodeEnum::FRTD => "fr-td",

        LanguageCodeEnum::FRTG => "fr-tg",

        LanguageCodeEnum::FRTN => "fr-tn",

        LanguageCodeEnum::FRVU => "fr-vu",

        LanguageCodeEnum::FRWF => "fr-wf",

        LanguageCodeEnum::FRYT => "fr-yt",

        LanguageCodeEnum::FUR => "fur",

        LanguageCodeEnum::FURIT => "fur-it",

        LanguageCodeEnum::FY => "fy",

        LanguageCodeEnum::FYNL => "fy-nl",

        LanguageCodeEnum::GA => "ga",

        LanguageCodeEnum::GAGB => "ga-gb",

        LanguageCodeEnum::GAIE => "ga-ie",

        LanguageCodeEnum::GD => "gd",

        LanguageCodeEnum::GDGB => "gd-gb",

        LanguageCodeEnum::GL => "gl",

        LanguageCodeEnum::GLES => "gl-es",

        LanguageCodeEnum::GSW => "gsw",

        LanguageCodeEnum::GSWCH => "gsw-ch",

        LanguageCodeEnum::GSWFR => "gsw-fr",

        LanguageCodeEnum::GSWLI => "gsw-li",

        LanguageCodeEnum::GU => "gu",

        LanguageCodeEnum::GUIN => "gu-in",

        LanguageCodeEnum::GUZ => "guz",

        LanguageCodeEnum::GUZKE => "guz-ke",

        LanguageCodeEnum::GV => "gv",

        LanguageCodeEnum::GVIM => "gv-im",

        LanguageCodeEnum::HA => "ha",

        LanguageCodeEnum::HAGH => "ha-gh",

        LanguageCodeEnum::HANE => "ha-ne",

        LanguageCodeEnum::HANG => "ha-ng",

        LanguageCodeEnum::HAW => "haw",

        LanguageCodeEnum::HAWUS => "haw-us",

        LanguageCodeEnum::HE => "he",

        LanguageCodeEnum::HEIL => "he-il",

        LanguageCodeEnum::HI => "hi",

        LanguageCodeEnum::HIIN => "hi-in",

        LanguageCodeEnum::HR => "hr",

        LanguageCodeEnum::HRBA => "hr-ba",

        LanguageCodeEnum::HRHR => "hr-hr",

        LanguageCodeEnum::HSB => "hsb",

        LanguageCodeEnum::HSBDE => "hsb-de",

        LanguageCodeEnum::HU => "hu",

        LanguageCodeEnum::HUHU => "hu-hu",

        LanguageCodeEnum::HY => "hy",

        LanguageCodeEnum::HYAM => "hy-am",

        LanguageCodeEnum::IA => "ia",

        LanguageCodeEnum::ID => "id",

        LanguageCodeEnum::IDID => "id-id",

        LanguageCodeEnum::IG => "ig",

        LanguageCodeEnum::IGNG => "ig-ng",

        LanguageCodeEnum::II => "ii",

        LanguageCodeEnum::IICN => "ii-cn",

        LanguageCodeEnum::IS => "is",

        LanguageCodeEnum::ISIS => "is-is",

        LanguageCodeEnum::IT => "it",

        LanguageCodeEnum::ITCH => "it-ch",

        LanguageCodeEnum::ITIT => "it-it",

        LanguageCodeEnum::ITSM => "it-sm",

        LanguageCodeEnum::ITVA => "it-va",

        LanguageCodeEnum::JA => "ja",

        LanguageCodeEnum::JAJP => "ja-jp",

        LanguageCodeEnum::JGO => "jgo",

        LanguageCodeEnum::JGOCM => "jgo-cm",

        LanguageCodeEnum::JMC => "jmc",

        LanguageCodeEnum::JMCTZ => "jmc-tz",

        LanguageCodeEnum::JV => "jv",

        LanguageCodeEnum::JVID => "jv-id",

        LanguageCodeEnum::KA => "ka",

        LanguageCodeEnum::KAGE => "ka-ge",

        LanguageCodeEnum::KAB => "kab",

        LanguageCodeEnum::KABDZ => "kab-dz",

        LanguageCodeEnum::KAM => "kam",

        LanguageCodeEnum::KAMKE => "kam-ke",

        LanguageCodeEnum::KDE => "kde",

        LanguageCodeEnum::KDETZ => "kde-tz",

        LanguageCodeEnum::KEA => "kea",

        LanguageCodeEnum::KEACV => "kea-cv",

        LanguageCodeEnum::KHQ => "khq",

        LanguageCodeEnum::KHQML => "khq-ml",

        LanguageCodeEnum::KI => "ki",

        LanguageCodeEnum::KIKE => "ki-ke",

        LanguageCodeEnum::KK => "kk",

        LanguageCodeEnum::KKKZ => "kk-kz",

        LanguageCodeEnum::KKJ => "kkj",

        LanguageCodeEnum::KKJCM => "kkj-cm",

        LanguageCodeEnum::KL => "kl",

        LanguageCodeEnum::KLGL => "kl-gl",

        LanguageCodeEnum::KLN => "kln",

        LanguageCodeEnum::KLNKE => "kln-ke",

        LanguageCodeEnum::KM => "km",

        LanguageCodeEnum::KMKH => "km-kh",

        LanguageCodeEnum::KN => "kn",

        LanguageCodeEnum::KNIN => "kn-in",

        LanguageCodeEnum::KO => "ko",

        LanguageCodeEnum::KOKP => "ko-kp",

        LanguageCodeEnum::KOKR => "ko-kr",

        LanguageCodeEnum::KOK => "kok",

        LanguageCodeEnum::KOKIN => "kok-in",

        LanguageCodeEnum::KS => "ks",

        LanguageCodeEnum::KSARAB => "ks-arab",

        LanguageCodeEnum::KSARABIN => "ks-arab-in",

        LanguageCodeEnum::KSB => "ksb",

        LanguageCodeEnum::KSBTZ => "ksb-tz",

        LanguageCodeEnum::KSF => "ksf",

        LanguageCodeEnum::KSFCM => "ksf-cm",

        LanguageCodeEnum::KSH => "ksh",

        LanguageCodeEnum::KSHDE => "ksh-de",

        LanguageCodeEnum::KU => "ku",

        LanguageCodeEnum::KUTR => "ku-tr",

        LanguageCodeEnum::KW => "kw",

        LanguageCodeEnum::KWGB => "kw-gb",

        LanguageCodeEnum::KY => "ky",

        LanguageCodeEnum::KYKG => "ky-kg",

        LanguageCodeEnum::LAG => "lag",

        LanguageCodeEnum::LAGTZ => "lag-tz",

        LanguageCodeEnum::LB => "lb",

        LanguageCodeEnum::LBLU => "lb-lu",

        LanguageCodeEnum::LG => "lg",

        LanguageCodeEnum::LGUG => "lg-ug",

        LanguageCodeEnum::LKT => "lkt",

        LanguageCodeEnum::LKTUS => "lkt-us",

        LanguageCodeEnum::LN => "ln",

        LanguageCodeEnum::LNAO => "ln-ao",

        LanguageCodeEnum::LNCD => "ln-cd",

        LanguageCodeEnum::LNCF => "ln-cf",

        LanguageCodeEnum::LNCG => "ln-cg",

        LanguageCodeEnum::LO => "lo",

        LanguageCodeEnum::LOLA => "lo-la",

        LanguageCodeEnum::LRC => "lrc",

        LanguageCodeEnum::LRCIQ => "lrc-iq",

        LanguageCodeEnum::LRCIR => "lrc-ir",

        LanguageCodeEnum::LT => "lt",

        LanguageCodeEnum::LTLT => "lt-lt",

        LanguageCodeEnum::LU => "lu",

        LanguageCodeEnum::LUCD => "lu-cd",

        LanguageCodeEnum::LUO => "luo",

        LanguageCodeEnum::LUOKE => "luo-ke",

        LanguageCodeEnum::LUY => "luy",

        LanguageCodeEnum::LUYKE => "luy-ke",

        LanguageCodeEnum::LV => "lv",

        LanguageCodeEnum::LVLV => "lv-lv",

        LanguageCodeEnum::MAI => "mai",

        LanguageCodeEnum::MAIIN => "mai-in",

        LanguageCodeEnum::MAS => "mas",

        LanguageCodeEnum::MASKE => "mas-ke",

        LanguageCodeEnum::MASTZ => "mas-tz",

        LanguageCodeEnum::MER => "mer",

        LanguageCodeEnum::MERKE => "mer-ke",

        LanguageCodeEnum::MFE => "mfe",

        LanguageCodeEnum::MFEMU => "mfe-mu",

        LanguageCodeEnum::MG => "mg",

        LanguageCodeEnum::MGMG => "mg-mg",

        LanguageCodeEnum::MGH => "mgh",

        LanguageCodeEnum::MGHMZ => "mgh-mz",

        LanguageCodeEnum::MGO => "mgo",

        LanguageCodeEnum::MGOCM => "mgo-cm",

        LanguageCodeEnum::MI => "mi",

        LanguageCodeEnum::MINZ => "mi-nz",

        LanguageCodeEnum::MK => "mk",

        LanguageCodeEnum::MKMK => "mk-mk",

        LanguageCodeEnum::ML => "ml",

        LanguageCodeEnum::MLIN => "ml-in",

        LanguageCodeEnum::MN => "mn",

        LanguageCodeEnum::MNMN => "mn-mn",

        LanguageCodeEnum::MNI => "mni",

        LanguageCodeEnum::MNIBENG => "mni-beng",

        LanguageCodeEnum::MNIBENGIN => "mni-beng-in",

        LanguageCodeEnum::MR => "mr",

        LanguageCodeEnum::MRIN => "mr-in",

        LanguageCodeEnum::MS => "ms",

        LanguageCodeEnum::MSBN => "ms-bn",

        LanguageCodeEnum::MSID => "ms-id",

        LanguageCodeEnum::MSMY => "ms-my",

        LanguageCodeEnum::MSSG => "ms-sg",

        LanguageCodeEnum::MT => "mt",

        LanguageCodeEnum::MTMT => "mt-mt",

        LanguageCodeEnum::MUA => "mua",

        LanguageCodeEnum::MUACM => "mua-cm",

        LanguageCodeEnum::MY => "my",

        LanguageCodeEnum::MYMM => "my-mm",

        LanguageCodeEnum::MZN => "mzn",

        LanguageCodeEnum::MZNIR => "mzn-ir",

        LanguageCodeEnum::NAQ => "naq",

        LanguageCodeEnum::NAQNA => "naq-na",

        LanguageCodeEnum::NB => "nb",

        LanguageCodeEnum::NBNO => "nb-no",

        LanguageCodeEnum::NBSJ => "nb-sj",

        LanguageCodeEnum::ND => "nd",

        LanguageCodeEnum::NDZW => "nd-zw",

        LanguageCodeEnum::NDS => "nds",

        LanguageCodeEnum::NDSDE => "nds-de",

        LanguageCodeEnum::NDSNL => "nds-nl",

        LanguageCodeEnum::NE => "ne",

        LanguageCodeEnum::NEIN => "ne-in",

        LanguageCodeEnum::NENP => "ne-np",

        LanguageCodeEnum::NL => "nl",

        LanguageCodeEnum::NLAW => "nl-aw",

        LanguageCodeEnum::NLBE => "nl-be",

        LanguageCodeEnum::NLBQ => "nl-bq",

        LanguageCodeEnum::NLCW => "nl-cw",

        LanguageCodeEnum::NLNL => "nl-nl",

        LanguageCodeEnum::NLSR => "nl-sr",

        LanguageCodeEnum::NLSX => "nl-sx",

        LanguageCodeEnum::NMG => "nmg",

        LanguageCodeEnum::NMGCM => "nmg-cm",

        LanguageCodeEnum::NN => "nn",

        LanguageCodeEnum::NNNO => "nn-no",

        LanguageCodeEnum::NNH => "nnh",

        LanguageCodeEnum::NNHCM => "nnh-cm",

        LanguageCodeEnum::NUS => "nus",

        LanguageCodeEnum::NUSSS => "nus-ss",

        LanguageCodeEnum::NYN => "nyn",

        LanguageCodeEnum::NYNUG => "nyn-ug",

        LanguageCodeEnum::OM => "om",

        LanguageCodeEnum::OMET => "om-et",

        LanguageCodeEnum::OMKE => "om-ke",

        LanguageCodeEnum::OR => "or",

        LanguageCodeEnum::ORIN => "or-in",

        LanguageCodeEnum::OS => "os",

        LanguageCodeEnum::OSGE => "os-ge",

        LanguageCodeEnum::OSRU => "os-ru",

        LanguageCodeEnum::PA => "pa",

        LanguageCodeEnum::PAARAB => "pa-arab",

        LanguageCodeEnum::PAARABPK => "pa-arab-pk",

        LanguageCodeEnum::PAGURU => "pa-guru",

        LanguageCodeEnum::PAGURUIN => "pa-guru-in",

        LanguageCodeEnum::PCM => "pcm",

        LanguageCodeEnum::PCMNG => "pcm-ng",

        LanguageCodeEnum::PL => "pl",

        LanguageCodeEnum::PLPL => "pl-pl",

        LanguageCodeEnum::PRG => "prg",

        LanguageCodeEnum::PS => "ps",

        LanguageCodeEnum::PSAF => "ps-af",

        LanguageCodeEnum::PSPK => "ps-pk",

        LanguageCodeEnum::PT => "pt",

        LanguageCodeEnum::PTAO => "pt-ao",

        LanguageCodeEnum::PTBR => "pt-br",

        LanguageCodeEnum::PTCH => "pt-ch",

        LanguageCodeEnum::PTCV => "pt-cv",

        LanguageCodeEnum::PTGQ => "pt-gq",

        LanguageCodeEnum::PTGW => "pt-gw",

        LanguageCodeEnum::PTLU => "pt-lu",

        LanguageCodeEnum::PTMO => "pt-mo",

        LanguageCodeEnum::PTMZ => "pt-mz",

        LanguageCodeEnum::PTPT => "pt-pt",

        LanguageCodeEnum::PTST => "pt-st",

        LanguageCodeEnum::PTTL => "pt-tl",

        LanguageCodeEnum::QU => "qu",

        LanguageCodeEnum::QUBO => "qu-bo",

        LanguageCodeEnum::QUEC => "qu-ec",

        LanguageCodeEnum::QUPE => "qu-pe",

        LanguageCodeEnum::RM => "rm",

        LanguageCodeEnum::RMCH => "rm-ch",

        LanguageCodeEnum::RN => "rn",

        LanguageCodeEnum::RNBI => "rn-bi",

        LanguageCodeEnum::RO => "ro",

        LanguageCodeEnum::ROMD => "ro-md",

        LanguageCodeEnum::RORO => "ro-ro",

        LanguageCodeEnum::ROF => "rof",

        LanguageCodeEnum::ROFTZ => "rof-tz",

        LanguageCodeEnum::RU => "ru",

        LanguageCodeEnum::RUBY => "ru-by",

        LanguageCodeEnum::RUKG => "ru-kg",

        LanguageCodeEnum::RUKZ => "ru-kz",

        LanguageCodeEnum::RUMD => "ru-md",

        LanguageCodeEnum::RURU => "ru-ru",

        LanguageCodeEnum::RUUA => "ru-ua",

        LanguageCodeEnum::RW => "rw",

        LanguageCodeEnum::RWRW => "rw-rw",

        LanguageCodeEnum::RWK => "rwk",

        LanguageCodeEnum::RWKTZ => "rwk-tz",

        LanguageCodeEnum::SAH => "sah",

        LanguageCodeEnum::SAHRU => "sah-ru",

        LanguageCodeEnum::SAQ => "saq",

        LanguageCodeEnum::SAQKE => "saq-ke",

        LanguageCodeEnum::SAT => "sat",

        LanguageCodeEnum::SATOLCK => "sat-olck",

        LanguageCodeEnum::SATOLCKIN => "sat-olck-in",

        LanguageCodeEnum::SBP => "sbp",

        LanguageCodeEnum::SBPTZ => "sbp-tz",

        LanguageCodeEnum::SD => "sd",

        LanguageCodeEnum::SDARAB => "sd-arab",

        LanguageCodeEnum::SDARABPK => "sd-arab-pk",

        LanguageCodeEnum::SDDEVA => "sd-deva",

        LanguageCodeEnum::SDDEVAIN => "sd-deva-in",

        LanguageCodeEnum::SE => "se",

        LanguageCodeEnum::SEFI => "se-fi",

        LanguageCodeEnum::SENO => "se-no",

        LanguageCodeEnum::SESE => "se-se",

        LanguageCodeEnum::SEH => "seh",

        LanguageCodeEnum::SEHMZ => "seh-mz",

        LanguageCodeEnum::SES => "ses",

        LanguageCodeEnum::SESML => "ses-ml",

        LanguageCodeEnum::SG => "sg",

        LanguageCodeEnum::SGCF => "sg-cf",

        LanguageCodeEnum::SHI => "shi",

        LanguageCodeEnum::SHILATN => "shi-latn",

        LanguageCodeEnum::SHILATNMA => "shi-latn-ma",

        LanguageCodeEnum::SHITFNG => "shi-tfng",

        LanguageCodeEnum::SHITFNGMA => "shi-tfng-ma",

        LanguageCodeEnum::SI => "si",

        LanguageCodeEnum::SILK => "si-lk",

        LanguageCodeEnum::SK => "sk",

        LanguageCodeEnum::SKSK => "sk-sk",

        LanguageCodeEnum::SL => "sl",

        LanguageCodeEnum::SLSI => "sl-si",

        LanguageCodeEnum::SMN => "smn",

        LanguageCodeEnum::SMNFI => "smn-fi",

        LanguageCodeEnum::SN => "sn",

        LanguageCodeEnum::SNZW => "sn-zw",

        LanguageCodeEnum::SO => "so",

        LanguageCodeEnum::SODJ => "so-dj",

        LanguageCodeEnum::SOET => "so-et",

        LanguageCodeEnum::SOKE => "so-ke",

        LanguageCodeEnum::SOSO => "so-so",

        LanguageCodeEnum::SQ => "sq",

        LanguageCodeEnum::SQAL => "sq-al",

        LanguageCodeEnum::SQMK => "sq-mk",

        LanguageCodeEnum::SQXK => "sq-xk",

        LanguageCodeEnum::SR => "sr",

        LanguageCodeEnum::SRCYRL => "sr-cyrl",

        LanguageCodeEnum::SRCYRLBA => "sr-cyrl-ba",

        LanguageCodeEnum::SRCYRLME => "sr-cyrl-me",

        LanguageCodeEnum::SRCYRLRS => "sr-cyrl-rs",

        LanguageCodeEnum::SRCYRLXK => "sr-cyrl-xk",

        LanguageCodeEnum::SRLATN => "sr-latn",

        LanguageCodeEnum::SRLATNBA => "sr-latn-ba",

        LanguageCodeEnum::SRLATNME => "sr-latn-me",

        LanguageCodeEnum::SRLATNRS => "sr-latn-rs",

        LanguageCodeEnum::SRLATNXK => "sr-latn-xk",

        LanguageCodeEnum::SU => "su",

        LanguageCodeEnum::SULATN => "su-latn",

        LanguageCodeEnum::SULATNID => "su-latn-id",

        LanguageCodeEnum::SV => "sv",

        LanguageCodeEnum::SVAX => "sv-ax",

        LanguageCodeEnum::SVFI => "sv-fi",

        LanguageCodeEnum::SVSE => "sv-se",

        LanguageCodeEnum::SW => "sw",

        LanguageCodeEnum::SWCD => "sw-cd",

        LanguageCodeEnum::SWKE => "sw-ke",

        LanguageCodeEnum::SWTZ => "sw-tz",

        LanguageCodeEnum::SWUG => "sw-ug",

        LanguageCodeEnum::TA => "ta",

        LanguageCodeEnum::TAIN => "ta-in",

        LanguageCodeEnum::TALK => "ta-lk",

        LanguageCodeEnum::TAMY => "ta-my",

        LanguageCodeEnum::TASG => "ta-sg",

        LanguageCodeEnum::TE => "te",

        LanguageCodeEnum::TEIN => "te-in",

        LanguageCodeEnum::TEO => "teo",

        LanguageCodeEnum::TEOKE => "teo-ke",

        LanguageCodeEnum::TEOUG => "teo-ug",

        LanguageCodeEnum::TG => "tg",

        LanguageCodeEnum::TGTJ => "tg-tj",

        LanguageCodeEnum::TH => "th",

        LanguageCodeEnum::THTH => "th-th",

        LanguageCodeEnum::TI => "ti",

        LanguageCodeEnum::TIER => "ti-er",

        LanguageCodeEnum::TIET => "ti-et",

        LanguageCodeEnum::TK => "tk",

        LanguageCodeEnum::TKTM => "tk-tm",

        LanguageCodeEnum::TO => "to",

        LanguageCodeEnum::TOTO => "to-to",

        LanguageCodeEnum::TR => "tr",

        LanguageCodeEnum::TRCY => "tr-cy",

        LanguageCodeEnum::TRTR => "tr-tr",

        LanguageCodeEnum::TT => "tt",

        LanguageCodeEnum::TTRU => "tt-ru",

        LanguageCodeEnum::TWQ => "twq",

        LanguageCodeEnum::TWQNE => "twq-ne",

        LanguageCodeEnum::TZM => "tzm",

        LanguageCodeEnum::TZMMA => "tzm-ma",

        LanguageCodeEnum::UG => "ug",

        LanguageCodeEnum::UGCN => "ug-cn",

        LanguageCodeEnum::UK => "uk",

        LanguageCodeEnum::UKUA => "uk-ua",

        LanguageCodeEnum::UR => "ur",

        LanguageCodeEnum::URIN => "ur-in",

        LanguageCodeEnum::URPK => "ur-pk",

        LanguageCodeEnum::UZ => "uz",

        LanguageCodeEnum::UZARAB => "uz-arab",

        LanguageCodeEnum::UZARABAF => "uz-arab-af",

        LanguageCodeEnum::UZCYRL => "uz-cyrl",

        LanguageCodeEnum::UZCYRLUZ => "uz-cyrl-uz",

        LanguageCodeEnum::UZLATN => "uz-latn",

        LanguageCodeEnum::UZLATNUZ => "uz-latn-uz",

        LanguageCodeEnum::VAI => "vai",

        LanguageCodeEnum::VAILATN => "vai-latn",

        LanguageCodeEnum::VAILATNLR => "vai-latn-lr",

        LanguageCodeEnum::VAIVAII => "vai-vaii",

        LanguageCodeEnum::VAIVAIILR => "vai-vaii-lr",

        LanguageCodeEnum::VI => "vi",

        LanguageCodeEnum::VIVN => "vi-vn",

        LanguageCodeEnum::VO => "vo",

        LanguageCodeEnum::VUN => "vun",

        LanguageCodeEnum::VUNTZ => "vun-tz",

        LanguageCodeEnum::WAE => "wae",

        LanguageCodeEnum::WAECH => "wae-ch",

        LanguageCodeEnum::WO => "wo",

        LanguageCodeEnum::WOSN => "wo-sn",

        LanguageCodeEnum::XH => "xh",

        LanguageCodeEnum::XHZA => "xh-za",

        LanguageCodeEnum::XOG => "xog",

        LanguageCodeEnum::XOGUG => "xog-ug",

        LanguageCodeEnum::YAV => "yav",

        LanguageCodeEnum::YAVCM => "yav-cm",

        LanguageCodeEnum::YI => "yi",

        LanguageCodeEnum::YO => "yo",

        LanguageCodeEnum::YOBJ => "yo-bj",

        LanguageCodeEnum::YONG => "yo-ng",

        LanguageCodeEnum::YUE => "yue",

        LanguageCodeEnum::YUEHANS => "yue-hans",

        LanguageCodeEnum::YUEHANSCN => "yue-hans-cn",

        LanguageCodeEnum::YUEHANT => "yue-hant",

        LanguageCodeEnum::YUEHANTHK => "yue-hant-hk",

        LanguageCodeEnum::ZGH => "zgh",

        LanguageCodeEnum::ZGHMA => "zgh-ma",

        LanguageCodeEnum::ZH => "zh",

        LanguageCodeEnum::ZHHANS => "zh-hans",

        LanguageCodeEnum::ZHHANSCN => "zh-hans-cn",

        LanguageCodeEnum::ZHHANSHK => "zh-hans-hk",

        LanguageCodeEnum::ZHHANSMO => "zh-hans-mo",

        LanguageCodeEnum::ZHHANSSG => "zh-hans-sg",

        LanguageCodeEnum::ZHHANT => "zh-hant",

        LanguageCodeEnum::ZHHANTHK => "zh-hant-hk",

        LanguageCodeEnum::ZHHANTMO => "zh-hant-mo",

        LanguageCodeEnum::ZHHANTTW => "zh-hant-tw",

        LanguageCodeEnum::ZU => "zu",

        LanguageCodeEnum::ZUZA => "zu-za",

    }
}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkAsPaidStrategyEnum {

    #[graphql(name = "TRANSACTION_FLOW")]
    TRANSACTIONFLOW,

    #[graphql(name = "PAYMENT_FLOW")]
    PAYMENTFLOW,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeasurementUnitsEnum {

    #[graphql(name = "MM")]
    MM,

    #[graphql(name = "CM")]
    CM,

    #[graphql(name = "DM")]
    DM,

    #[graphql(name = "M")]
    M,

    #[graphql(name = "KM")]
    KM,

    #[graphql(name = "FT")]
    FT,

    #[graphql(name = "YD")]
    YD,

    #[graphql(name = "INCH")]
    INCH,

    #[graphql(name = "SQ_MM")]
    SQMM,

    #[graphql(name = "SQ_CM")]
    SQCM,

    #[graphql(name = "SQ_DM")]
    SQDM,

    #[graphql(name = "SQ_M")]
    SQM,

    #[graphql(name = "SQ_KM")]
    SQKM,

    #[graphql(name = "SQ_FT")]
    SQFT,

    #[graphql(name = "SQ_YD")]
    SQYD,

    #[graphql(name = "SQ_INCH")]
    SQINCH,

    #[graphql(name = "CUBIC_MILLIMETER")]
    CUBICMILLIMETER,

    #[graphql(name = "CUBIC_CENTIMETER")]
    CUBICCENTIMETER,

    #[graphql(name = "CUBIC_DECIMETER")]
    CUBICDECIMETER,

    #[graphql(name = "CUBIC_METER")]
    CUBICMETER,

    #[graphql(name = "LITER")]
    LITER,

    #[graphql(name = "CUBIC_FOOT")]
    CUBICFOOT,

    #[graphql(name = "CUBIC_INCH")]
    CUBICINCH,

    #[graphql(name = "CUBIC_YARD")]
    CUBICYARD,

    #[graphql(name = "QT")]
    QT,

    #[graphql(name = "PINT")]
    PINT,

    #[graphql(name = "FL_OZ")]
    FLOZ,

    #[graphql(name = "ACRE_IN")]
    ACREIN,

    #[graphql(name = "ACRE_FT")]
    ACREFT,

    #[graphql(name = "G")]
    G,

    #[graphql(name = "LB")]
    LB,

    #[graphql(name = "OZ")]
    OZ,

    #[graphql(name = "KG")]
    KG,

    #[graphql(name = "TONNE")]
    TONNE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MediaChoicesSortField {

    #[graphql(name = "ID")]
    ID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuErrorCode {

    #[graphql(name = "CANNOT_ASSIGN_NODE")]
    CANNOTASSIGNNODE,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_MENU_ITEM")]
    INVALIDMENUITEM,

    #[graphql(name = "NO_MENU_ITEM_PROVIDED")]
    NOMENUITEMPROVIDED,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "TOO_MANY_MENU_ITEMS")]
    TOOMANYMENUITEMS,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuItemsSortField {

    #[graphql(name = "NAME")]
    NAME,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "ITEMS_COUNT")]
    ITEMSCOUNT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MetadataErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "NOT_UPDATED")]
    NOTUPDATED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavigationType {

    #[graphql(name = "MAIN")]
    MAIN,

    #[graphql(name = "SECONDARY")]
    SECONDARY,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderAction {

    #[graphql(name = "CAPTURE")]
    CAPTURE,

    #[graphql(name = "MARK_AS_PAID")]
    MARKASPAID,

    #[graphql(name = "REFUND")]
    REFUND,

    #[graphql(name = "VOID")]
    VOID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderAuthorizeStatusEnum {

    #[graphql(name = "NONE")]
    NONE,

    #[graphql(name = "PARTIAL")]
    PARTIAL,

    #[graphql(name = "FULL")]
    FULL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderBulkCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "BULK_LIMIT")]
    BULKLIMIT,

    #[graphql(name = "TOO_MANY_IDENTIFIERS")]
    TOOMANYIDENTIFIERS,

    #[graphql(name = "FUTURE_DATE")]
    FUTUREDATE,

    #[graphql(name = "INVALID_QUANTITY")]
    INVALIDQUANTITY,

    #[graphql(name = "PRICE_ERROR")]
    PRICEERROR,

    #[graphql(name = "NOTE_LENGTH")]
    NOTELENGTH,

    #[graphql(name = "INSUFFICIENT_STOCK")]
    INSUFFICIENTSTOCK,

    #[graphql(name = "NON_EXISTING_STOCK")]
    NONEXISTINGSTOCK,

    #[graphql(name = "NO_RELATED_ORDER_LINE")]
    NORELATEDORDERLINE,

    #[graphql(name = "NEGATIVE_INDEX")]
    NEGATIVEINDEX,

    #[graphql(name = "ORDER_LINE_FULFILLMENT_LINE_MISMATCH")]
    ORDERLINEFULFILLMENTLINEMISMATCH,

    #[graphql(name = "METADATA_KEY_REQUIRED")]
    METADATAKEYREQUIRED,

    #[graphql(name = "INCORRECT_CURRENCY")]
    INCORRECTCURRENCY,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderChargeStatusEnum {

    #[graphql(name = "NONE")]
    NONE,

    #[graphql(name = "PARTIAL")]
    PARTIAL,

    #[graphql(name = "FULL")]
    FULL,

    #[graphql(name = "OVERCHARGED")]
    OVERCHARGED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderCreateFromCheckoutErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "CHECKOUT_NOT_FOUND")]
    CHECKOUTNOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "INSUFFICIENT_STOCK")]
    INSUFFICIENTSTOCK,

    #[graphql(name = "VOUCHER_NOT_APPLICABLE")]
    VOUCHERNOTAPPLICABLE,

    #[graphql(name = "GIFT_CARD_NOT_APPLICABLE")]
    GIFTCARDNOTAPPLICABLE,

    #[graphql(name = "TAX_ERROR")]
    TAXERROR,

    #[graphql(name = "SHIPPING_METHOD_NOT_SET")]
    SHIPPINGMETHODNOTSET,

    #[graphql(name = "BILLING_ADDRESS_NOT_SET")]
    BILLINGADDRESSNOTSET,

    #[graphql(name = "SHIPPING_ADDRESS_NOT_SET")]
    SHIPPINGADDRESSNOTSET,

    #[graphql(name = "INVALID_SHIPPING_METHOD")]
    INVALIDSHIPPINGMETHOD,

    #[graphql(name = "NO_LINES")]
    NOLINES,

    #[graphql(name = "EMAIL_NOT_SET")]
    EMAILNOTSET,

    #[graphql(name = "UNAVAILABLE_VARIANT_IN_CHANNEL")]
    UNAVAILABLEVARIANTINCHANNEL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderDirection {

    #[graphql(name = "ASC")]
    ASC,

    #[graphql(name = "DESC")]
    DESC,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderDiscountType {

    #[graphql(name = "SALE")]
    SALE,

    #[graphql(name = "VOUCHER")]
    VOUCHER,

    #[graphql(name = "MANUAL")]
    MANUAL,

    #[graphql(name = "PROMOTION")]
    PROMOTION,

    #[graphql(name = "ORDER_PROMOTION")]
    ORDERPROMOTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderErrorCode {

    #[graphql(name = "BILLING_ADDRESS_NOT_SET")]
    BILLINGADDRESSNOTSET,

    #[graphql(name = "CANNOT_CANCEL_FULFILLMENT")]
    CANNOTCANCELFULFILLMENT,

    #[graphql(name = "CANNOT_CANCEL_ORDER")]
    CANNOTCANCELORDER,

    #[graphql(name = "CANNOT_DELETE")]
    CANNOTDELETE,

    #[graphql(name = "CANNOT_DISCOUNT")]
    CANNOTDISCOUNT,

    #[graphql(name = "CANNOT_REFUND")]
    CANNOTREFUND,

    #[graphql(name = "CANNOT_FULFILL_UNPAID_ORDER")]
    CANNOTFULFILLUNPAIDORDER,

    #[graphql(name = "CAPTURE_INACTIVE_PAYMENT")]
    CAPTUREINACTIVEPAYMENT,

    #[graphql(name = "GIFT_CARD_LINE")]
    GIFTCARDLINE,

    #[graphql(name = "NOT_EDITABLE")]
    NOTEDITABLE,

    #[graphql(name = "FULFILL_ORDER_LINE")]
    FULFILLORDERLINE,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "PRODUCT_NOT_PUBLISHED")]
    PRODUCTNOTPUBLISHED,

    #[graphql(name = "PRODUCT_UNAVAILABLE_FOR_PURCHASE")]
    PRODUCTUNAVAILABLEFORPURCHASE,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "ORDER_NO_SHIPPING_ADDRESS")]
    ORDERNOSHIPPINGADDRESS,

    #[graphql(name = "PAYMENT_ERROR")]
    PAYMENTERROR,

    #[graphql(name = "PAYMENT_MISSING")]
    PAYMENTMISSING,

    #[graphql(name = "TRANSACTION_ERROR")]
    TRANSACTIONERROR,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "SHIPPING_METHOD_NOT_APPLICABLE")]
    SHIPPINGMETHODNOTAPPLICABLE,

    #[graphql(name = "SHIPPING_METHOD_REQUIRED")]
    SHIPPINGMETHODREQUIRED,

    #[graphql(name = "TAX_ERROR")]
    TAXERROR,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "VOID_INACTIVE_PAYMENT")]
    VOIDINACTIVEPAYMENT,

    #[graphql(name = "ZERO_QUANTITY")]
    ZEROQUANTITY,

    #[graphql(name = "INVALID_QUANTITY")]
    INVALIDQUANTITY,

    #[graphql(name = "INSUFFICIENT_STOCK")]
    INSUFFICIENTSTOCK,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "NOT_AVAILABLE_IN_CHANNEL")]
    NOTAVAILABLEINCHANNEL,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "INVALID_VOUCHER")]
    INVALIDVOUCHER,

    #[graphql(name = "INVALID_VOUCHER_CODE")]
    INVALIDVOUCHERCODE,

    #[graphql(name = "NON_EDITABLE_GIFT_LINE")]
    NONEDITABLEGIFTLINE,

    #[graphql(name = "NON_REMOVABLE_GIFT_LINE")]
    NONREMOVABLEGIFTLINE,

    #[graphql(name = "MISSING_ADDRESS_DATA")]
    MISSINGADDRESSDATA,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderEventsEmailsEnum {

    #[graphql(name = "PAYMENT_CONFIRMATION")]
    PAYMENTCONFIRMATION,

    #[graphql(name = "CONFIRMED")]
    CONFIRMED,

    #[graphql(name = "SHIPPING_CONFIRMATION")]
    SHIPPINGCONFIRMATION,

    #[graphql(name = "TRACKING_UPDATED")]
    TRACKINGUPDATED,

    #[graphql(name = "ORDER_CONFIRMATION")]
    ORDERCONFIRMATION,

    #[graphql(name = "ORDER_CANCEL")]
    ORDERCANCEL,

    #[graphql(name = "ORDER_REFUND")]
    ORDERREFUND,

    #[graphql(name = "FULFILLMENT_CONFIRMATION")]
    FULFILLMENTCONFIRMATION,

    #[graphql(name = "DIGITAL_LINKS")]
    DIGITALLINKS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderEventsEnum {

    #[graphql(name = "DRAFT_CREATED")]
    DRAFTCREATED,

    #[graphql(name = "DRAFT_CREATED_FROM_REPLACE")]
    DRAFTCREATEDFROMREPLACE,

    #[graphql(name = "ADDED_PRODUCTS")]
    ADDEDPRODUCTS,

    #[graphql(name = "REMOVED_PRODUCTS")]
    REMOVEDPRODUCTS,

    #[graphql(name = "PLACED")]
    PLACED,

    #[graphql(name = "PLACED_FROM_DRAFT")]
    PLACEDFROMDRAFT,

    #[graphql(name = "PLACED_AUTOMATICALLY_FROM_PAID_CHECKOUT")]
    PLACEDAUTOMATICALLYFROMPAIDCHECKOUT,

    #[graphql(name = "OVERSOLD_ITEMS")]
    OVERSOLDITEMS,

    #[graphql(name = "CANCELED")]
    CANCELED,

    #[graphql(name = "EXPIRED")]
    EXPIRED,

    #[graphql(name = "ORDER_MARKED_AS_PAID")]
    ORDERMARKEDASPAID,

    #[graphql(name = "ORDER_FULLY_PAID")]
    ORDERFULLYPAID,

    #[graphql(name = "ORDER_REPLACEMENT_CREATED")]
    ORDERREPLACEMENTCREATED,

    #[graphql(name = "ORDER_DISCOUNT_ADDED")]
    ORDERDISCOUNTADDED,

    #[graphql(name = "ORDER_DISCOUNT_AUTOMATICALLY_UPDATED")]
    ORDERDISCOUNTAUTOMATICALLYUPDATED,

    #[graphql(name = "ORDER_DISCOUNT_UPDATED")]
    ORDERDISCOUNTUPDATED,

    #[graphql(name = "ORDER_DISCOUNT_DELETED")]
    ORDERDISCOUNTDELETED,

    #[graphql(name = "ORDER_LINE_DISCOUNT_UPDATED")]
    ORDERLINEDISCOUNTUPDATED,

    #[graphql(name = "ORDER_LINE_DISCOUNT_REMOVED")]
    ORDERLINEDISCOUNTREMOVED,

    #[graphql(name = "ORDER_LINE_PRODUCT_DELETED")]
    ORDERLINEPRODUCTDELETED,

    #[graphql(name = "ORDER_LINE_VARIANT_DELETED")]
    ORDERLINEVARIANTDELETED,

    #[graphql(name = "UPDATED_ADDRESS")]
    UPDATEDADDRESS,

    #[graphql(name = "EMAIL_SENT")]
    EMAILSENT,

    #[graphql(name = "CONFIRMED")]
    CONFIRMED,

    #[graphql(name = "PAYMENT_AUTHORIZED")]
    PAYMENTAUTHORIZED,

    #[graphql(name = "PAYMENT_CAPTURED")]
    PAYMENTCAPTURED,

    #[graphql(name = "EXTERNAL_SERVICE_NOTIFICATION")]
    EXTERNALSERVICENOTIFICATION,

    #[graphql(name = "PAYMENT_REFUNDED")]
    PAYMENTREFUNDED,

    #[graphql(name = "PAYMENT_VOIDED")]
    PAYMENTVOIDED,

    #[graphql(name = "PAYMENT_FAILED")]
    PAYMENTFAILED,

    #[graphql(name = "TRANSACTION_EVENT")]
    TRANSACTIONEVENT,

    #[graphql(name = "TRANSACTION_CHARGE_REQUESTED")]
    TRANSACTIONCHARGEREQUESTED,

    #[graphql(name = "TRANSACTION_REFUND_REQUESTED")]
    TRANSACTIONREFUNDREQUESTED,

    #[graphql(name = "TRANSACTION_CANCEL_REQUESTED")]
    TRANSACTIONCANCELREQUESTED,

    #[graphql(name = "TRANSACTION_MARK_AS_PAID_FAILED")]
    TRANSACTIONMARKASPAIDFAILED,

    #[graphql(name = "INVOICE_REQUESTED")]
    INVOICEREQUESTED,

    #[graphql(name = "INVOICE_GENERATED")]
    INVOICEGENERATED,

    #[graphql(name = "INVOICE_UPDATED")]
    INVOICEUPDATED,

    #[graphql(name = "INVOICE_SENT")]
    INVOICESENT,

    #[graphql(name = "FULFILLMENT_CANCELED")]
    FULFILLMENTCANCELED,

    #[graphql(name = "FULFILLMENT_RESTOCKED_ITEMS")]
    FULFILLMENTRESTOCKEDITEMS,

    #[graphql(name = "FULFILLMENT_FULFILLED_ITEMS")]
    FULFILLMENTFULFILLEDITEMS,

    #[graphql(name = "FULFILLMENT_REFUNDED")]
    FULFILLMENTREFUNDED,

    #[graphql(name = "FULFILLMENT_RETURNED")]
    FULFILLMENTRETURNED,

    #[graphql(name = "FULFILLMENT_REPLACED")]
    FULFILLMENTREPLACED,

    #[graphql(name = "FULFILLMENT_AWAITS_APPROVAL")]
    FULFILLMENTAWAITSAPPROVAL,

    #[graphql(name = "TRACKING_UPDATED")]
    TRACKINGUPDATED,

    #[graphql(name = "NOTE_ADDED")]
    NOTEADDED,

    #[graphql(name = "NOTE_UPDATED")]
    NOTEUPDATED,

    #[graphql(name = "OTHER")]
    OTHER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderGrantRefundCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "NOT_CONFIGURED")]
    NOTCONFIGURED,

    #[graphql(name = "SHIPPING_COSTS_ALREADY_GRANTED")]
    SHIPPINGCOSTSALREADYGRANTED,

    #[graphql(name = "AMOUNT_GREATER_THAN_AVAILABLE")]
    AMOUNTGREATERTHANAVAILABLE,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderGrantRefundCreateLineErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "QUANTITY_GREATER_THAN_AVAILABLE")]
    QUANTITYGREATERTHANAVAILABLE,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_CONFIGURED")]
    NOTCONFIGURED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderGrantRefundUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "NOT_CONFIGURED")]
    NOTCONFIGURED,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "AMOUNT_GREATER_THAN_AVAILABLE")]
    AMOUNTGREATERTHANAVAILABLE,

    #[graphql(name = "SHIPPING_COSTS_ALREADY_GRANTED")]
    SHIPPINGCOSTSALREADYGRANTED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderGrantRefundUpdateLineErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "QUANTITY_GREATER_THAN_AVAILABLE")]
    QUANTITYGREATERTHANAVAILABLE,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_CONFIGURED")]
    NOTCONFIGURED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderGrantedRefundStatusEnum {

    #[graphql(name = "NONE")]
    NONE,

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "SUCCESS")]
    SUCCESS,

    #[graphql(name = "FAILURE")]
    FAILURE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderNoteAddErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderNoteUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderOriginEnum {

    #[graphql(name = "CHECKOUT")]
    CHECKOUT,

    #[graphql(name = "DRAFT")]
    DRAFT,

    #[graphql(name = "REISSUE")]
    REISSUE,

    #[graphql(name = "BULK_CREATE")]
    BULKCREATE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderSettingsErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderSortField {

    #[graphql(name = "NUMBER")]
    NUMBER,

    #[graphql(name = "RANK")]
    RANK,

    #[graphql(name = "CREATION_DATE")]
    CREATIONDATE,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

    #[graphql(name = "CUSTOMER")]
    CUSTOMER,

    #[graphql(name = "PAYMENT")]
    PAYMENT,

    #[graphql(name = "FULFILLMENT_STATUS")]
    FULFILLMENTSTATUS,

    #[graphql(name = "STATUS")]
    STATUS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderStatus {

    #[graphql(name = "DRAFT")]
    DRAFT,

    #[graphql(name = "UNCONFIRMED")]
    UNCONFIRMED,

    #[graphql(name = "UNFULFILLED")]
    UNFULFILLED,

    #[graphql(name = "PARTIALLY_FULFILLED")]
    PARTIALLYFULFILLED,

    #[graphql(name = "PARTIALLY_RETURNED")]
    PARTIALLYRETURNED,

    #[graphql(name = "RETURNED")]
    RETURNED,

    #[graphql(name = "FULFILLED")]
    FULFILLED,

    #[graphql(name = "CANCELED")]
    CANCELED,

    #[graphql(name = "EXPIRED")]
    EXPIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrderStatusFilter {

    #[graphql(name = "READY_TO_FULFILL")]
    READYTOFULFILL,

    #[graphql(name = "READY_TO_CAPTURE")]
    READYTOCAPTURE,

    #[graphql(name = "UNFULFILLED")]
    UNFULFILLED,

    #[graphql(name = "UNCONFIRMED")]
    UNCONFIRMED,

    #[graphql(name = "PARTIALLY_FULFILLED")]
    PARTIALLYFULFILLED,

    #[graphql(name = "FULFILLED")]
    FULFILLED,

    #[graphql(name = "CANCELED")]
    CANCELED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "ATTRIBUTE_ALREADY_ASSIGNED")]
    ATTRIBUTEALREADYASSIGNED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageSortField {

    #[graphql(name = "TITLE")]
    TITLE,

    #[graphql(name = "SLUG")]
    SLUG,

    #[graphql(name = "VISIBILITY")]
    VISIBILITY,

    #[graphql(name = "CREATION_DATE")]
    CREATIONDATE,

    #[graphql(name = "PUBLICATION_DATE")]
    PUBLICATIONDATE,

    #[graphql(name = "PUBLISHED_AT")]
    PUBLISHEDAT,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "RANK")]
    RANK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PageTypeSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "SLUG")]
    SLUG,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PasswordLoginModeEnum {

    #[graphql(name = "ENABLED")]
    ENABLED,

    #[graphql(name = "CUSTOMERS_ONLY")]
    CUSTOMERSONLY,

    #[graphql(name = "DISABLED")]
    DISABLED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentChargeStatusEnum {

    #[graphql(name = "NOT_CHARGED")]
    NOTCHARGED,

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "PARTIALLY_CHARGED")]
    PARTIALLYCHARGED,

    #[graphql(name = "FULLY_CHARGED")]
    FULLYCHARGED,

    #[graphql(name = "PARTIALLY_REFUNDED")]
    PARTIALLYREFUNDED,

    #[graphql(name = "FULLY_REFUNDED")]
    FULLYREFUNDED,

    #[graphql(name = "REFUSED")]
    REFUSED,

    #[graphql(name = "CANCELLED")]
    CANCELLED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentErrorCode {

    #[graphql(name = "BILLING_ADDRESS_NOT_SET")]
    BILLINGADDRESSNOTSET,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "PARTIAL_PAYMENT_NOT_ALLOWED")]
    PARTIALPAYMENTNOTALLOWED,

    #[graphql(name = "SHIPPING_ADDRESS_NOT_SET")]
    SHIPPINGADDRESSNOTSET,

    #[graphql(name = "INVALID_SHIPPING_METHOD")]
    INVALIDSHIPPINGMETHOD,

    #[graphql(name = "SHIPPING_METHOD_NOT_SET")]
    SHIPPINGMETHODNOTSET,

    #[graphql(name = "PAYMENT_ERROR")]
    PAYMENTERROR,

    #[graphql(name = "NOT_SUPPORTED_GATEWAY")]
    NOTSUPPORTEDGATEWAY,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "BALANCE_CHECK_ERROR")]
    BALANCECHECKERROR,

    #[graphql(name = "CHECKOUT_EMAIL_NOT_SET")]
    CHECKOUTEMAILNOTSET,

    #[graphql(name = "UNAVAILABLE_VARIANT_IN_CHANNEL")]
    UNAVAILABLEVARIANTINCHANNEL,

    #[graphql(name = "NO_CHECKOUT_LINES")]
    NOCHECKOUTLINES,

    #[graphql(name = "CHECKOUT_COMPLETION_IN_PROGRESS")]
    CHECKOUTCOMPLETIONINPROGRESS,

    #[graphql(name = "CHECKOUT_HAS_TRANSACTION")]
    CHECKOUTHASTRANSACTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentGatewayConfigErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentGatewayInitializeErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentGatewayInitializeTokenizationErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "GATEWAY_ERROR")]
    GATEWAYERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentGatewayInitializeTokenizationResult {

    #[graphql(name = "SUCCESSFULLY_INITIALIZED")]
    SUCCESSFULLYINITIALIZED,

    #[graphql(name = "FAILED_TO_INITIALIZE")]
    FAILEDTOINITIALIZE,

    #[graphql(name = "FAILED_TO_DELIVER")]
    FAILEDTODELIVER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentMethodInitializeTokenizationErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "GATEWAY_ERROR")]
    GATEWAYERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentMethodProcessTokenizationErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "GATEWAY_ERROR")]
    GATEWAYERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentMethodTokenizationResult {

    #[graphql(name = "SUCCESSFULLY_TOKENIZED")]
    SUCCESSFULLYTOKENIZED,

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "ADDITIONAL_ACTION_REQUIRED")]
    ADDITIONALACTIONREQUIRED,

    #[graphql(name = "FAILED_TO_TOKENIZE")]
    FAILEDTOTOKENIZE,

    #[graphql(name = "FAILED_TO_DELIVER")]
    FAILEDTODELIVER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PaymentMethodTypeEnum {

    #[graphql(name = "CARD")]
    CARD,

    #[graphql(name = "OTHER")]
    OTHER,

    #[graphql(name = "GIFT_CARD")]
    GIFTCARD,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PermissionEnum {

    #[graphql(name = "MANAGE_USERS")]
    MANAGEUSERS,

    #[graphql(name = "MANAGE_STAFF")]
    MANAGESTAFF,

    #[graphql(name = "IMPERSONATE_USER")]
    IMPERSONATEUSER,

    #[graphql(name = "MANAGE_APPS")]
    MANAGEAPPS,

    #[graphql(name = "MANAGE_OBSERVABILITY")]
    MANAGEOBSERVABILITY,

    #[graphql(name = "MANAGE_CHECKOUTS")]
    MANAGECHECKOUTS,

    #[graphql(name = "HANDLE_CHECKOUTS")]
    HANDLECHECKOUTS,

    #[graphql(name = "HANDLE_TAXES")]
    HANDLETAXES,

    #[graphql(name = "MANAGE_TAXES")]
    MANAGETAXES,

    #[graphql(name = "MANAGE_CHANNELS")]
    MANAGECHANNELS,

    #[graphql(name = "MANAGE_CUSTOMER_TYPES_AND_ATTRIBUTES")]
    MANAGECUSTOMERTYPESANDATTRIBUTES,

    #[graphql(name = "MANAGE_DISCOUNTS")]
    MANAGEDISCOUNTS,

    #[graphql(name = "MANAGE_GIFT_CARD")]
    MANAGEGIFTCARD,

    #[graphql(name = "MANAGE_MENUS")]
    MANAGEMENUS,

    #[graphql(name = "MANAGE_ORDERS")]
    MANAGEORDERS,

    #[graphql(name = "MANAGE_ORDERS_IMPORT")]
    MANAGEORDERSIMPORT,

    #[graphql(name = "MANAGE_PAGES")]
    MANAGEPAGES,

    #[graphql(name = "MANAGE_PAGE_TYPES_AND_ATTRIBUTES")]
    MANAGEPAGETYPESANDATTRIBUTES,

    #[graphql(name = "HANDLE_PAYMENTS")]
    HANDLEPAYMENTS,

    #[graphql(name = "MANAGE_PLUGINS")]
    MANAGEPLUGINS,

    #[graphql(name = "MANAGE_PRODUCTS")]
    MANAGEPRODUCTS,

    #[graphql(name = "MANAGE_PRODUCT_TYPES_AND_ATTRIBUTES")]
    MANAGEPRODUCTTYPESANDATTRIBUTES,

    #[graphql(name = "MANAGE_SHIPPING")]
    MANAGESHIPPING,

    #[graphql(name = "MANAGE_SETTINGS")]
    MANAGESETTINGS,

    #[graphql(name = "MANAGE_TRANSLATIONS")]
    MANAGETRANSLATIONS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PermissionGroupErrorCode {

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "ASSIGN_NON_STAFF_MEMBER")]
    ASSIGNNONSTAFFMEMBER,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "CANNOT_REMOVE_FROM_LAST_GROUP")]
    CANNOTREMOVEFROMLASTGROUP,

    #[graphql(name = "LEFT_NOT_MANAGEABLE_PERMISSION")]
    LEFTNOTMANAGEABLEPERMISSION,

    #[graphql(name = "OUT_OF_SCOPE_PERMISSION")]
    OUTOFSCOPEPERMISSION,

    #[graphql(name = "OUT_OF_SCOPE_USER")]
    OUTOFSCOPEUSER,

    #[graphql(name = "OUT_OF_SCOPE_CHANNEL")]
    OUTOFSCOPECHANNEL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PermissionGroupSortField {

    #[graphql(name = "NAME")]
    NAME,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PluginConfigurationType {

    #[graphql(name = "PER_CHANNEL")]
    PERCHANNEL,

    #[graphql(name = "GLOBAL")]
    GLOBAL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PluginErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "PLUGIN_MISCONFIGURED")]
    PLUGINMISCONFIGURED,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PluginSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "IS_ACTIVE")]
    ISACTIVE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PostalCodeRuleInclusionTypeEnum {

    #[graphql(name = "INCLUDE")]
    INCLUDE,

    #[graphql(name = "EXCLUDE")]
    EXCLUDE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductAttributeType {

    #[graphql(name = "PRODUCT")]
    PRODUCT,

    #[graphql(name = "VARIANT")]
    VARIANT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductBulkCreateErrorCode {

    #[graphql(name = "ATTRIBUTE_ALREADY_ASSIGNED")]
    ATTRIBUTEALREADYASSIGNED,

    #[graphql(name = "ATTRIBUTE_CANNOT_BE_ASSIGNED")]
    ATTRIBUTECANNOTBEASSIGNED,

    #[graphql(name = "ATTRIBUTE_VARIANTS_DISABLED")]
    ATTRIBUTEVARIANTSDISABLED,

    #[graphql(name = "BLANK")]
    BLANK,

    #[graphql(name = "MAX_LENGTH")]
    MAXLENGTH,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_PRICE")]
    INVALIDPRICE,

    #[graphql(name = "PRODUCT_WITHOUT_CATEGORY")]
    PRODUCTWITHOUTCATEGORY,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "PRODUCT_NOT_ASSIGNED_TO_CHANNEL")]
    PRODUCTNOTASSIGNEDTOCHANNEL,

    #[graphql(name = "UNSUPPORTED_MEDIA_PROVIDER")]
    UNSUPPORTEDMEDIAPROVIDER,

    #[graphql(name = "FILE_SIZE_LIMIT_EXCEEDED")]
    FILESIZELIMITEXCEEDED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "ATTRIBUTE_ALREADY_ASSIGNED")]
    ATTRIBUTEALREADYASSIGNED,

    #[graphql(name = "ATTRIBUTE_CANNOT_BE_ASSIGNED")]
    ATTRIBUTECANNOTBEASSIGNED,

    #[graphql(name = "ATTRIBUTE_VARIANTS_DISABLED")]
    ATTRIBUTEVARIANTSDISABLED,

    #[graphql(name = "MEDIA_ALREADY_ASSIGNED")]
    MEDIAALREADYASSIGNED,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_PRICE")]
    INVALIDPRICE,

    #[graphql(name = "PRODUCT_WITHOUT_CATEGORY")]
    PRODUCTWITHOUTCATEGORY,

    #[graphql(name = "NOT_PRODUCTS_IMAGE")]
    NOTPRODUCTSIMAGE,

    #[graphql(name = "NOT_PRODUCTS_VARIANT")]
    NOTPRODUCTSVARIANT,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "CANNOT_MANAGE_PRODUCT_WITHOUT_VARIANT")]
    CANNOTMANAGEPRODUCTWITHOUTVARIANT,

    #[graphql(name = "PRODUCT_NOT_ASSIGNED_TO_CHANNEL")]
    PRODUCTNOTASSIGNEDTOCHANNEL,

    #[graphql(name = "UNSUPPORTED_MEDIA_PROVIDER")]
    UNSUPPORTEDMEDIAPROVIDER,

    #[graphql(name = "PREORDER_VARIANT_CANNOT_BE_DEACTIVATED")]
    PREORDERVARIANTCANNOTBEDEACTIVATED,

    #[graphql(name = "INVALID_FILE_TYPE")]
    INVALIDFILETYPE,

    #[graphql(name = "UNSUPPORTED_MIME_TYPE")]
    UNSUPPORTEDMIMETYPE,

    #[graphql(name = "FILE_SIZE_LIMIT_EXCEEDED")]
    FILESIZELIMITEXCEEDED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductFieldEnum {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "DESCRIPTION")]
    DESCRIPTION,

    #[graphql(name = "PRODUCT_TYPE")]
    PRODUCTTYPE,

    #[graphql(name = "CATEGORY")]
    CATEGORY,

    #[graphql(name = "PRODUCT_WEIGHT")]
    PRODUCTWEIGHT,

    #[graphql(name = "COLLECTIONS")]
    COLLECTIONS,

    #[graphql(name = "CHARGE_TAXES")]
    CHARGETAXES,

    #[graphql(name = "PRODUCT_MEDIA")]
    PRODUCTMEDIA,

    #[graphql(name = "VARIANT_ID")]
    VARIANTID,

    #[graphql(name = "VARIANT_SKU")]
    VARIANTSKU,

    #[graphql(name = "VARIANT_WEIGHT")]
    VARIANTWEIGHT,

    #[graphql(name = "VARIANT_MEDIA")]
    VARIANTMEDIA,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductMediaTranslateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductMediaType {

    #[graphql(name = "IMAGE")]
    IMAGE,

    #[graphql(name = "VIDEO")]
    VIDEO,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductOrderField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "RANK")]
    RANK,

    #[graphql(name = "PRICE")]
    PRICE,

    #[graphql(name = "MINIMAL_PRICE")]
    MINIMALPRICE,

    #[graphql(name = "LAST_MODIFIED")]
    LASTMODIFIED,

    #[graphql(name = "DATE")]
    DATE,

    #[graphql(name = "TYPE")]
    TYPE,

    #[graphql(name = "PUBLISHED")]
    PUBLISHED,

    #[graphql(name = "PUBLICATION_DATE")]
    PUBLICATIONDATE,

    #[graphql(name = "PUBLISHED_AT")]
    PUBLISHEDAT,

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

    #[graphql(name = "COLLECTION")]
    COLLECTION,

    #[graphql(name = "RATING")]
    RATING,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductTranslateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductTypeConfigurable {

    #[graphql(name = "CONFIGURABLE")]
    CONFIGURABLE,

    #[graphql(name = "SIMPLE")]
    SIMPLE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductTypeEnum {

    #[graphql(name = "DIGITAL")]
    DIGITAL,

    #[graphql(name = "SHIPPABLE")]
    SHIPPABLE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductTypeKindEnum {

    #[graphql(name = "NORMAL")]
    NORMAL,

    #[graphql(name = "GIFT_CARD")]
    GIFTCARD,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductTypeSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "DIGITAL")]
    DIGITAL,

    #[graphql(name = "SHIPPING_REQUIRED")]
    SHIPPINGREQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductVariantBulkErrorCode {

    #[graphql(name = "ATTRIBUTE_ALREADY_ASSIGNED")]
    ATTRIBUTEALREADYASSIGNED,

    #[graphql(name = "ATTRIBUTE_CANNOT_BE_ASSIGNED")]
    ATTRIBUTECANNOTBEASSIGNED,

    #[graphql(name = "ATTRIBUTE_VARIANTS_DISABLED")]
    ATTRIBUTEVARIANTSDISABLED,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "INVALID_PRICE")]
    INVALIDPRICE,

    #[graphql(name = "NOT_PRODUCTS_VARIANT")]
    NOTPRODUCTSVARIANT,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "PRODUCT_NOT_ASSIGNED_TO_CHANNEL")]
    PRODUCTNOTASSIGNEDTOCHANNEL,

    #[graphql(name = "STOCK_ALREADY_EXISTS")]
    STOCKALREADYEXISTS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductVariantSortField {

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

    #[graphql(name = "ID")]
    ID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProductVariantTranslateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "MULTIPLE_CURRENCIES_NOT_ALLOWED")]
    MULTIPLECURRENCIESNOTALLOWED,

    #[graphql(name = "INVALID_PRECISION")]
    INVALIDPRECISION,

    #[graphql(name = "MISSING_CHANNELS")]
    MISSINGCHANNELS,

    #[graphql(name = "RULES_NUMBER_LIMIT")]
    RULESNUMBERLIMIT,

    #[graphql(name = "GIFTS_NUMBER_LIMIT")]
    GIFTSNUMBERLIMIT,

    #[graphql(name = "INVALID_GIFT_TYPE")]
    INVALIDGIFTTYPE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionEventsEnum {

    #[graphql(name = "PROMOTION_CREATED")]
    PROMOTIONCREATED,

    #[graphql(name = "PROMOTION_UPDATED")]
    PROMOTIONUPDATED,

    #[graphql(name = "PROMOTION_STARTED")]
    PROMOTIONSTARTED,

    #[graphql(name = "PROMOTION_ENDED")]
    PROMOTIONENDED,

    #[graphql(name = "RULE_CREATED")]
    RULECREATED,

    #[graphql(name = "RULE_UPDATED")]
    RULEUPDATED,

    #[graphql(name = "RULE_DELETED")]
    RULEDELETED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionRuleCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "MULTIPLE_CURRENCIES_NOT_ALLOWED")]
    MULTIPLECURRENCIESNOTALLOWED,

    #[graphql(name = "INVALID_PRECISION")]
    INVALIDPRECISION,

    #[graphql(name = "MISSING_CHANNELS")]
    MISSINGCHANNELS,

    #[graphql(name = "RULES_NUMBER_LIMIT")]
    RULESNUMBERLIMIT,

    #[graphql(name = "GIFTS_NUMBER_LIMIT")]
    GIFTSNUMBERLIMIT,

    #[graphql(name = "INVALID_GIFT_TYPE")]
    INVALIDGIFTTYPE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionRuleDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionRuleUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "MISSING_CHANNELS")]
    MISSINGCHANNELS,

    #[graphql(name = "MULTIPLE_CURRENCIES_NOT_ALLOWED")]
    MULTIPLECURRENCIESNOTALLOWED,

    #[graphql(name = "INVALID_PRECISION")]
    INVALIDPRECISION,

    #[graphql(name = "INVALID_GIFT_TYPE")]
    INVALIDGIFTTYPE,

    #[graphql(name = "GIFTS_NUMBER_LIMIT")]
    GIFTSNUMBERLIMIT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "START_DATE")]
    STARTDATE,

    #[graphql(name = "END_DATE")]
    ENDDATE,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionTypeEnum {

    #[graphql(name = "CATALOGUE")]
    CATALOGUE,

    #[graphql(name = "ORDER")]
    ORDER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PromotionUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "INVALID")]
    INVALID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefundSettingsErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportingPeriod {

    #[graphql(name = "TODAY")]
    TODAY,

    #[graphql(name = "THIS_MONTH")]
    THISMONTH,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReturnSettingsErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RewardTypeEnum {

    #[graphql(name = "SUBTOTAL_DISCOUNT")]
    SUBTOTALDISCOUNT,

    #[graphql(name = "GIFT")]
    GIFT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RewardValueTypeEnum {

    #[graphql(name = "FIXED")]
    FIXED,

    #[graphql(name = "PERCENTAGE")]
    PERCENTAGE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaleSortField {

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "START_DATE")]
    STARTDATE,

    #[graphql(name = "END_DATE")]
    ENDDATE,

    #[graphql(name = "VALUE")]
    VALUE,

    #[graphql(name = "TYPE")]
    TYPE,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaleType {

    #[graphql(name = "FIXED")]
    FIXED,

    #[graphql(name = "PERCENTAGE")]
    PERCENTAGE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SendConfirmationEmailErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "ACCOUNT_CONFIRMED")]
    ACCOUNTCONFIRMED,

    #[graphql(name = "CONFIRMATION_ALREADY_REQUESTED")]
    CONFIRMATIONALREADYREQUESTED,

    #[graphql(name = "MISSING_CHANNEL_SLUG")]
    MISSINGCHANNELSLUG,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShippingErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "MAX_LESS_THAN_MIN")]
    MAXLESSTHANMIN,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShippingMethodTypeEnum {

    #[graphql(name = "PRICE")]
    PRICE,

    #[graphql(name = "WEIGHT")]
    WEIGHT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "CANNOT_FETCH_TAX_RATES")]
    CANNOTFETCHTAXRATES,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "PASSWORD_AUTH_RESTRICTION")]
    PASSWORDAUTHRESTRICTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StaffMemberStatus {

    #[graphql(name = "ACTIVE")]
    ACTIVE,

    #[graphql(name = "DEACTIVATED")]
    DEACTIVATED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StockAvailability {

    #[graphql(name = "IN_STOCK")]
    INSTOCK,

    #[graphql(name = "OUT_OF_STOCK")]
    OUTOFSTOCK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StockBulkUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StockErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StockUpdatePolicyEnum {

    #[graphql(name = "SKIP")]
    SKIP,

    #[graphql(name = "UPDATE")]
    UPDATE,

    #[graphql(name = "FORCE")]
    FORCE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StorePaymentMethodEnum {

    #[graphql(name = "ON_SESSION")]
    ONSESSION,

    #[graphql(name = "OFF_SESSION")]
    OFFSESSION,

    #[graphql(name = "NONE")]
    NONE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoredPaymentMethodRequestDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "CHANNEL_INACTIVE")]
    CHANNELINACTIVE,

    #[graphql(name = "GATEWAY_ERROR")]
    GATEWAYERROR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoredPaymentMethodRequestDeleteResult {

    #[graphql(name = "SUCCESSFULLY_DELETED")]
    SUCCESSFULLYDELETED,

    #[graphql(name = "FAILED_TO_DELETE")]
    FAILEDTODELETE,

    #[graphql(name = "FAILED_TO_DELIVER")]
    FAILEDTODELIVER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxCalculationStrategy {

    #[graphql(name = "FLAT_RATES")]
    FLATRATES,

    #[graphql(name = "TAX_APP")]
    TAXAPP,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxClassCreateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxClassDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxClassSortField {

    #[graphql(name = "NAME")]
    NAME,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxClassUpdateErrorCode {

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxConfigurationUpdateErrorCode {

    #[graphql(name = "DUPLICATED_INPUT_ITEM")]
    DUPLICATEDINPUTITEM,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxCountryConfigurationDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxCountryConfigurationUpdateErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "ONLY_ONE_DEFAULT_COUNTRY_RATE_ALLOWED")]
    ONLYONEDEFAULTCOUNTRYRATEALLOWED,

    #[graphql(name = "CANNOT_CREATE_NEGATIVE_RATE")]
    CANNOTCREATENEGATIVERATE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxExemptionManageErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "NOT_EDITABLE_ORDER")]
    NOTEDITABLEORDER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaxableObjectDiscountTypeEnum {

    #[graphql(name = "SUBTOTAL")]
    SUBTOTAL,

    #[graphql(name = "SHIPPING")]
    SHIPPING,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThumbnailFormatEnum {

    #[graphql(name = "ORIGINAL")]
    ORIGINAL,

    #[graphql(name = "AVIF")]
    AVIF,

    #[graphql(name = "WEBP")]
    WEBP,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimePeriodTypeEnum {

    #[graphql(name = "DAY")]
    DAY,

    #[graphql(name = "WEEK")]
    WEEK,

    #[graphql(name = "MONTH")]
    MONTH,

    #[graphql(name = "YEAR")]
    YEAR,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenizedPaymentFlowEnum {

    #[graphql(name = "INTERACTIVE")]
    INTERACTIVE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionActionEnum {

    #[graphql(name = "CHARGE")]
    CHARGE,

    #[graphql(name = "REFUND")]
    REFUND,

    #[graphql(name = "CANCEL")]
    CANCEL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionCreateErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INCORRECT_CURRENCY")]
    INCORRECTCURRENCY,

    #[graphql(name = "METADATA_KEY_REQUIRED")]
    METADATAKEYREQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionEventReportErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INCORRECT_DETAILS")]
    INCORRECTDETAILS,

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionEventTypeEnum {

    #[graphql(name = "AUTHORIZATION_SUCCESS")]
    AUTHORIZATIONSUCCESS,

    #[graphql(name = "AUTHORIZATION_FAILURE")]
    AUTHORIZATIONFAILURE,

    #[graphql(name = "AUTHORIZATION_ADJUSTMENT")]
    AUTHORIZATIONADJUSTMENT,

    #[graphql(name = "AUTHORIZATION_REQUEST")]
    AUTHORIZATIONREQUEST,

    #[graphql(name = "AUTHORIZATION_ACTION_REQUIRED")]
    AUTHORIZATIONACTIONREQUIRED,

    #[graphql(name = "CHARGE_ACTION_REQUIRED")]
    CHARGEACTIONREQUIRED,

    #[graphql(name = "CHARGE_SUCCESS")]
    CHARGESUCCESS,

    #[graphql(name = "CHARGE_FAILURE")]
    CHARGEFAILURE,

    #[graphql(name = "CHARGE_BACK")]
    CHARGEBACK,

    #[graphql(name = "CHARGE_REQUEST")]
    CHARGEREQUEST,

    #[graphql(name = "REFUND_SUCCESS")]
    REFUNDSUCCESS,

    #[graphql(name = "REFUND_FAILURE")]
    REFUNDFAILURE,

    #[graphql(name = "REFUND_REVERSE")]
    REFUNDREVERSE,

    #[graphql(name = "REFUND_REQUEST")]
    REFUNDREQUEST,

    #[graphql(name = "CANCEL_SUCCESS")]
    CANCELSUCCESS,

    #[graphql(name = "CANCEL_FAILURE")]
    CANCELFAILURE,

    #[graphql(name = "CANCEL_REQUEST")]
    CANCELREQUEST,

    #[graphql(name = "INFO")]
    INFO,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionFlowStrategyEnum {

    #[graphql(name = "AUTHORIZATION")]
    AUTHORIZATION,

    #[graphql(name = "CHARGE")]
    CHARGE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionInitializeErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "CHECKOUT_COMPLETION_IN_PROGRESS")]
    CHECKOUTCOMPLETIONINPROGRESS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionKind {

    #[graphql(name = "EXTERNAL")]
    EXTERNAL,

    #[graphql(name = "AUTH")]
    AUTH,

    #[graphql(name = "PENDING")]
    PENDING,

    #[graphql(name = "ACTION_TO_CONFIRM")]
    ACTIONTOCONFIRM,

    #[graphql(name = "REFUND")]
    REFUND,

    #[graphql(name = "REFUND_ONGOING")]
    REFUNDONGOING,

    #[graphql(name = "CAPTURE")]
    CAPTURE,

    #[graphql(name = "VOID")]
    VOID,

    #[graphql(name = "CONFIRM")]
    CONFIRM,

    #[graphql(name = "CANCEL")]
    CANCEL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionProcessErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "TRANSACTION_ALREADY_PROCESSED")]
    TRANSACTIONALREADYPROCESSED,

    #[graphql(name = "MISSING_PAYMENT_APP_RELATION")]
    MISSINGPAYMENTAPPRELATION,

    #[graphql(name = "MISSING_PAYMENT_APP")]
    MISSINGPAYMENTAPP,

    #[graphql(name = "CHECKOUT_COMPLETION_IN_PROGRESS")]
    CHECKOUTCOMPLETIONINPROGRESS,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionRequestActionErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "MISSING_TRANSACTION_ACTION_REQUEST_WEBHOOK")]
    MISSINGTRANSACTIONACTIONREQUESTWEBHOOK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionRequestRefundForGrantedRefundErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "AMOUNT_GREATER_THAN_AVAILABLE")]
    AMOUNTGREATERTHANAVAILABLE,

    #[graphql(name = "MISSING_TRANSACTION_ACTION_REQUEST_WEBHOOK")]
    MISSINGTRANSACTIONACTIONREQUESTWEBHOOK,

    #[graphql(name = "REFUND_ALREADY_PROCESSED")]
    REFUNDALREADYPROCESSED,

    #[graphql(name = "REFUND_IS_PENDING")]
    REFUNDISPENDING,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionSortField {

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "MODIFIED_AT")]
    MODIFIEDAT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TransactionUpdateErrorCode {

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INCORRECT_CURRENCY")]
    INCORRECTCURRENCY,

    #[graphql(name = "METADATA_KEY_REQUIRED")]
    METADATAKEYREQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TranslatableKinds {

    #[graphql(name = "ATTRIBUTE")]
    ATTRIBUTE,

    #[graphql(name = "ATTRIBUTE_VALUE")]
    ATTRIBUTEVALUE,

    #[graphql(name = "CATEGORY")]
    CATEGORY,

    #[graphql(name = "COLLECTION")]
    COLLECTION,

    #[graphql(name = "MENU_ITEM")]
    MENUITEM,

    #[graphql(name = "PAGE")]
    PAGE,

    #[graphql(name = "PRODUCT")]
    PRODUCT,

    #[graphql(name = "PRODUCT_MEDIA")]
    PRODUCTMEDIA,

    #[graphql(name = "PROMOTION")]
    PROMOTION,

    #[graphql(name = "PROMOTION_RULE")]
    PROMOTIONRULE,

    #[graphql(name = "SALE")]
    SALE,

    #[graphql(name = "SHIPPING_METHOD")]
    SHIPPINGMETHOD,

    #[graphql(name = "VARIANT")]
    VARIANT,

    #[graphql(name = "VOUCHER")]
    VOUCHER,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TranslationErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum UploadErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID_FILE_TYPE")]
    INVALIDFILETYPE,

    #[graphql(name = "UNSUPPORTED_MIME_TYPE")]
    UNSUPPORTEDMIMETYPE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum UserSortField {

    #[graphql(name = "FIRST_NAME")]
    FIRSTNAME,

    #[graphql(name = "LAST_NAME")]
    LASTNAME,

    #[graphql(name = "EMAIL")]
    EMAIL,

    #[graphql(name = "ORDER_COUNT")]
    ORDERCOUNT,

    #[graphql(name = "CREATED_AT")]
    CREATEDAT,

    #[graphql(name = "LAST_MODIFIED_AT")]
    LASTMODIFIEDAT,

    #[graphql(name = "RANK")]
    RANK,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VariantAttributeScope {

    #[graphql(name = "ALL")]
    ALL,

    #[graphql(name = "VARIANT_SELECTION")]
    VARIANTSELECTION,

    #[graphql(name = "NOT_VARIANT_SELECTION")]
    NOTVARIANTSELECTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VolumeUnitsEnum {

    #[graphql(name = "CUBIC_MILLIMETER")]
    CUBICMILLIMETER,

    #[graphql(name = "CUBIC_CENTIMETER")]
    CUBICCENTIMETER,

    #[graphql(name = "CUBIC_DECIMETER")]
    CUBICDECIMETER,

    #[graphql(name = "CUBIC_METER")]
    CUBICMETER,

    #[graphql(name = "LITER")]
    LITER,

    #[graphql(name = "CUBIC_FOOT")]
    CUBICFOOT,

    #[graphql(name = "CUBIC_INCH")]
    CUBICINCH,

    #[graphql(name = "CUBIC_YARD")]
    CUBICYARD,

    #[graphql(name = "QT")]
    QT,

    #[graphql(name = "PINT")]
    PINT,

    #[graphql(name = "FL_OZ")]
    FLOZ,

    #[graphql(name = "ACRE_IN")]
    ACREIN,

    #[graphql(name = "ACRE_FT")]
    ACREFT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoucherCodeBulkDeleteErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID")]
    INVALID,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoucherDiscountType {

    #[graphql(name = "FIXED")]
    FIXED,

    #[graphql(name = "PERCENTAGE")]
    PERCENTAGE,

    #[graphql(name = "SHIPPING")]
    SHIPPING,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoucherSortField {

    #[graphql(name = "CODE")]
    CODE,

    #[graphql(name = "NAME")]
    NAME,

    #[graphql(name = "START_DATE")]
    STARTDATE,

    #[graphql(name = "END_DATE")]
    ENDDATE,

    #[graphql(name = "VALUE")]
    VALUE,

    #[graphql(name = "TYPE")]
    TYPE,

    #[graphql(name = "USAGE_LIMIT")]
    USAGELIMIT,

    #[graphql(name = "MINIMUM_SPENT_AMOUNT")]
    MINIMUMSPENTAMOUNT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum VoucherTypeEnum {

    #[graphql(name = "SHIPPING")]
    SHIPPING,

    #[graphql(name = "ENTIRE_ORDER")]
    ENTIREORDER,

    #[graphql(name = "SPECIFIC_PRODUCT")]
    SPECIFICPRODUCT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WarehouseClickAndCollectOptionEnum {

    #[graphql(name = "DISABLED")]
    DISABLED,

    #[graphql(name = "LOCAL")]
    LOCAL,

    #[graphql(name = "ALL")]
    ALL,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WarehouseErrorCode {

    #[graphql(name = "ALREADY_EXISTS")]
    ALREADYEXISTS,

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WarehouseSortField {

    #[graphql(name = "NAME")]
    NAME,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookDryRunErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID_ID")]
    INVALIDID,

    #[graphql(name = "MISSING_PERMISSION")]
    MISSINGPERMISSION,

    #[graphql(name = "TYPE_NOT_SUPPORTED")]
    TYPENOTSUPPORTED,

    #[graphql(name = "SYNTAX")]
    SYNTAX,

    #[graphql(name = "MISSING_SUBSCRIPTION")]
    MISSINGSUBSCRIPTION,

    #[graphql(name = "UNABLE_TO_PARSE")]
    UNABLETOPARSE,

    #[graphql(name = "MISSING_EVENT")]
    MISSINGEVENT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "INVALID")]
    INVALID,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "REQUIRED")]
    REQUIRED,

    #[graphql(name = "UNIQUE")]
    UNIQUE,

    #[graphql(name = "DELETE_FAILED")]
    DELETEFAILED,

    #[graphql(name = "SYNTAX")]
    SYNTAX,

    #[graphql(name = "MISSING_SUBSCRIPTION")]
    MISSINGSUBSCRIPTION,

    #[graphql(name = "UNABLE_TO_PARSE")]
    UNABLETOPARSE,

    #[graphql(name = "MISSING_EVENT")]
    MISSINGEVENT,

    #[graphql(name = "INVALID_CUSTOM_HEADERS")]
    INVALIDCUSTOMHEADERS,

    #[graphql(name = "INVALID_NOTIFY_WITH_SUBSCRIPTION")]
    INVALIDNOTIFYWITHSUBSCRIPTION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookEventTypeAsyncEnum {

    #[graphql(name = "ANY_EVENTS")]
    ANYEVENTS,

    #[graphql(name = "ACCOUNT_CONFIRMATION_REQUESTED")]
    ACCOUNTCONFIRMATIONREQUESTED,

    #[graphql(name = "ACCOUNT_CHANGE_EMAIL_REQUESTED")]
    ACCOUNTCHANGEEMAILREQUESTED,

    #[graphql(name = "ACCOUNT_EMAIL_CHANGED")]
    ACCOUNTEMAILCHANGED,

    #[graphql(name = "ACCOUNT_SET_PASSWORD_REQUESTED")]
    ACCOUNTSETPASSWORDREQUESTED,

    #[graphql(name = "ACCOUNT_CONFIRMED")]
    ACCOUNTCONFIRMED,

    #[graphql(name = "ACCOUNT_DELETE_REQUESTED")]
    ACCOUNTDELETEREQUESTED,

    #[graphql(name = "ACCOUNT_DELETED")]
    ACCOUNTDELETED,

    #[graphql(name = "ADDRESS_CREATED")]
    ADDRESSCREATED,

    #[graphql(name = "ADDRESS_UPDATED")]
    ADDRESSUPDATED,

    #[graphql(name = "ADDRESS_DELETED")]
    ADDRESSDELETED,

    #[graphql(name = "APP_INSTALLED")]
    APPINSTALLED,

    #[graphql(name = "APP_UPDATED")]
    APPUPDATED,

    #[graphql(name = "APP_DELETED")]
    APPDELETED,

    #[graphql(name = "APP_STATUS_CHANGED")]
    APPSTATUSCHANGED,

    #[graphql(name = "ATTRIBUTE_CREATED")]
    ATTRIBUTECREATED,

    #[graphql(name = "ATTRIBUTE_UPDATED")]
    ATTRIBUTEUPDATED,

    #[graphql(name = "ATTRIBUTE_DELETED")]
    ATTRIBUTEDELETED,

    #[graphql(name = "ATTRIBUTE_VALUE_CREATED")]
    ATTRIBUTEVALUECREATED,

    #[graphql(name = "ATTRIBUTE_VALUE_UPDATED")]
    ATTRIBUTEVALUEUPDATED,

    #[graphql(name = "ATTRIBUTE_VALUE_DELETED")]
    ATTRIBUTEVALUEDELETED,

    #[graphql(name = "CATEGORY_CREATED")]
    CATEGORYCREATED,

    #[graphql(name = "CATEGORY_UPDATED")]
    CATEGORYUPDATED,

    #[graphql(name = "CATEGORY_DELETED")]
    CATEGORYDELETED,

    #[graphql(name = "CHANNEL_CREATED")]
    CHANNELCREATED,

    #[graphql(name = "CHANNEL_UPDATED")]
    CHANNELUPDATED,

    #[graphql(name = "CHANNEL_DELETED")]
    CHANNELDELETED,

    #[graphql(name = "CHANNEL_STATUS_CHANGED")]
    CHANNELSTATUSCHANGED,

    #[graphql(name = "CHANNEL_METADATA_UPDATED")]
    CHANNELMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_CREATED")]
    GIFTCARDCREATED,

    #[graphql(name = "GIFT_CARD_UPDATED")]
    GIFTCARDUPDATED,

    #[graphql(name = "GIFT_CARD_DELETED")]
    GIFTCARDDELETED,

    #[graphql(name = "GIFT_CARD_SENT")]
    GIFTCARDSENT,

    #[graphql(name = "GIFT_CARD_STATUS_CHANGED")]
    GIFTCARDSTATUSCHANGED,

    #[graphql(name = "GIFT_CARD_METADATA_UPDATED")]
    GIFTCARDMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_EXPORT_COMPLETED")]
    GIFTCARDEXPORTCOMPLETED,

    #[graphql(name = "MENU_CREATED")]
    MENUCREATED,

    #[graphql(name = "MENU_UPDATED")]
    MENUUPDATED,

    #[graphql(name = "MENU_DELETED")]
    MENUDELETED,

    #[graphql(name = "MENU_ITEM_CREATED")]
    MENUITEMCREATED,

    #[graphql(name = "MENU_ITEM_UPDATED")]
    MENUITEMUPDATED,

    #[graphql(name = "MENU_ITEM_DELETED")]
    MENUITEMDELETED,

    #[graphql(name = "ORDER_CREATED")]
    ORDERCREATED,

    #[graphql(name = "ORDER_CONFIRMED")]
    ORDERCONFIRMED,

    #[graphql(name = "ORDER_PAID")]
    ORDERPAID,

    #[graphql(name = "ORDER_FULLY_PAID")]
    ORDERFULLYPAID,

    #[graphql(name = "ORDER_REFUNDED")]
    ORDERREFUNDED,

    #[graphql(name = "ORDER_FULLY_REFUNDED")]
    ORDERFULLYREFUNDED,

    #[graphql(name = "ORDER_UPDATED")]
    ORDERUPDATED,

    #[graphql(name = "ORDER_CANCELLED")]
    ORDERCANCELLED,

    #[graphql(name = "ORDER_EXPIRED")]
    ORDEREXPIRED,

    #[graphql(name = "ORDER_FULFILLED")]
    ORDERFULFILLED,

    #[graphql(name = "ORDER_METADATA_UPDATED")]
    ORDERMETADATAUPDATED,

    #[graphql(name = "ORDER_BULK_CREATED")]
    ORDERBULKCREATED,

    #[graphql(name = "FULFILLMENT_CREATED")]
    FULFILLMENTCREATED,

    #[graphql(name = "FULFILLMENT_CANCELED")]
    FULFILLMENTCANCELED,

    #[graphql(name = "FULFILLMENT_APPROVED")]
    FULFILLMENTAPPROVED,

    #[graphql(name = "FULFILLMENT_METADATA_UPDATED")]
    FULFILLMENTMETADATAUPDATED,

    #[graphql(name = "FULFILLMENT_TRACKING_NUMBER_UPDATED")]
    FULFILLMENTTRACKINGNUMBERUPDATED,

    #[graphql(name = "DRAFT_ORDER_CREATED")]
    DRAFTORDERCREATED,

    #[graphql(name = "DRAFT_ORDER_UPDATED")]
    DRAFTORDERUPDATED,

    #[graphql(name = "DRAFT_ORDER_DELETED")]
    DRAFTORDERDELETED,

    #[graphql(name = "SALE_CREATED")]
    SALECREATED,

    #[graphql(name = "SALE_UPDATED")]
    SALEUPDATED,

    #[graphql(name = "SALE_DELETED")]
    SALEDELETED,

    #[graphql(name = "SALE_TOGGLE")]
    SALETOGGLE,

    #[graphql(name = "PROMOTION_CREATED")]
    PROMOTIONCREATED,

    #[graphql(name = "PROMOTION_UPDATED")]
    PROMOTIONUPDATED,

    #[graphql(name = "PROMOTION_DELETED")]
    PROMOTIONDELETED,

    #[graphql(name = "PROMOTION_STARTED")]
    PROMOTIONSTARTED,

    #[graphql(name = "PROMOTION_ENDED")]
    PROMOTIONENDED,

    #[graphql(name = "PROMOTION_RULE_CREATED")]
    PROMOTIONRULECREATED,

    #[graphql(name = "PROMOTION_RULE_UPDATED")]
    PROMOTIONRULEUPDATED,

    #[graphql(name = "PROMOTION_RULE_DELETED")]
    PROMOTIONRULEDELETED,

    #[graphql(name = "INVOICE_REQUESTED")]
    INVOICEREQUESTED,

    #[graphql(name = "INVOICE_DELETED")]
    INVOICEDELETED,

    #[graphql(name = "INVOICE_SENT")]
    INVOICESENT,

    #[graphql(name = "CUSTOMER_CREATED")]
    CUSTOMERCREATED,

    #[graphql(name = "CUSTOMER_UPDATED")]
    CUSTOMERUPDATED,

    #[graphql(name = "CUSTOMER_DELETED")]
    CUSTOMERDELETED,

    #[graphql(name = "CUSTOMER_METADATA_UPDATED")]
    CUSTOMERMETADATAUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_CREATED")]
    CUSTOMERTYPECREATED,

    #[graphql(name = "CUSTOMER_TYPE_UPDATED")]
    CUSTOMERTYPEUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_DELETED")]
    CUSTOMERTYPEDELETED,

    #[graphql(name = "COLLECTION_CREATED")]
    COLLECTIONCREATED,

    #[graphql(name = "COLLECTION_UPDATED")]
    COLLECTIONUPDATED,

    #[graphql(name = "COLLECTION_DELETED")]
    COLLECTIONDELETED,

    #[graphql(name = "COLLECTION_METADATA_UPDATED")]
    COLLECTIONMETADATAUPDATED,

    #[graphql(name = "PRODUCT_CREATED")]
    PRODUCTCREATED,

    #[graphql(name = "PRODUCT_UPDATED")]
    PRODUCTUPDATED,

    #[graphql(name = "PRODUCT_DELETED")]
    PRODUCTDELETED,

    #[graphql(name = "PRODUCT_METADATA_UPDATED")]
    PRODUCTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_EXPORT_COMPLETED")]
    PRODUCTEXPORTCOMPLETED,

    #[graphql(name = "PRODUCT_MEDIA_CREATED")]
    PRODUCTMEDIACREATED,

    #[graphql(name = "PRODUCT_MEDIA_UPDATED")]
    PRODUCTMEDIAUPDATED,

    #[graphql(name = "PRODUCT_MEDIA_DELETED")]
    PRODUCTMEDIADELETED,

    #[graphql(name = "PRODUCT_VARIANT_CREATED")]
    PRODUCTVARIANTCREATED,

    #[graphql(name = "PRODUCT_VARIANT_UPDATED")]
    PRODUCTVARIANTUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_DELETED")]
    PRODUCTVARIANTDELETED,

    #[graphql(name = "PRODUCT_VARIANT_METADATA_UPDATED")]
    PRODUCTVARIANTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK")]
    PRODUCTVARIANTOUTOFSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK")]
    PRODUCTVARIANTBACKINSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_STOCK_UPDATED")]
    PRODUCTVARIANTSTOCKUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTOUTOFSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTBACKINSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTOUTOFSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTBACKINSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_DISCOUNTED_PRICE_UPDATED")]
    PRODUCTVARIANTDISCOUNTEDPRICEUPDATED,

    #[graphql(name = "CHECKOUT_CREATED")]
    CHECKOUTCREATED,

    #[graphql(name = "CHECKOUT_UPDATED")]
    CHECKOUTUPDATED,

    #[graphql(name = "CHECKOUT_FULLY_AUTHORIZED")]
    CHECKOUTFULLYAUTHORIZED,

    #[graphql(name = "CHECKOUT_FULLY_PAID")]
    CHECKOUTFULLYPAID,

    #[graphql(name = "CHECKOUT_METADATA_UPDATED")]
    CHECKOUTMETADATAUPDATED,

    #[graphql(name = "NOTIFY_USER")]
    NOTIFYUSER,

    #[graphql(name = "PAGE_CREATED")]
    PAGECREATED,

    #[graphql(name = "PAGE_UPDATED")]
    PAGEUPDATED,

    #[graphql(name = "PAGE_DELETED")]
    PAGEDELETED,

    #[graphql(name = "PAGE_TYPE_CREATED")]
    PAGETYPECREATED,

    #[graphql(name = "PAGE_TYPE_UPDATED")]
    PAGETYPEUPDATED,

    #[graphql(name = "PAGE_TYPE_DELETED")]
    PAGETYPEDELETED,

    #[graphql(name = "PERMISSION_GROUP_CREATED")]
    PERMISSIONGROUPCREATED,

    #[graphql(name = "PERMISSION_GROUP_UPDATED")]
    PERMISSIONGROUPUPDATED,

    #[graphql(name = "PERMISSION_GROUP_DELETED")]
    PERMISSIONGROUPDELETED,

    #[graphql(name = "SHIPPING_PRICE_CREATED")]
    SHIPPINGPRICECREATED,

    #[graphql(name = "SHIPPING_PRICE_UPDATED")]
    SHIPPINGPRICEUPDATED,

    #[graphql(name = "SHIPPING_PRICE_DELETED")]
    SHIPPINGPRICEDELETED,

    #[graphql(name = "SHIPPING_ZONE_CREATED")]
    SHIPPINGZONECREATED,

    #[graphql(name = "SHIPPING_ZONE_UPDATED")]
    SHIPPINGZONEUPDATED,

    #[graphql(name = "SHIPPING_ZONE_DELETED")]
    SHIPPINGZONEDELETED,

    #[graphql(name = "SHIPPING_ZONE_METADATA_UPDATED")]
    SHIPPINGZONEMETADATAUPDATED,

    #[graphql(name = "STAFF_CREATED")]
    STAFFCREATED,

    #[graphql(name = "STAFF_UPDATED")]
    STAFFUPDATED,

    #[graphql(name = "STAFF_DELETED")]
    STAFFDELETED,

    #[graphql(name = "STAFF_SET_PASSWORD_REQUESTED")]
    STAFFSETPASSWORDREQUESTED,

    #[graphql(name = "TRANSACTION_ITEM_METADATA_UPDATED")]
    TRANSACTIONITEMMETADATAUPDATED,

    #[graphql(name = "TRANSLATION_CREATED")]
    TRANSLATIONCREATED,

    #[graphql(name = "TRANSLATION_UPDATED")]
    TRANSLATIONUPDATED,

    #[graphql(name = "WAREHOUSE_CREATED")]
    WAREHOUSECREATED,

    #[graphql(name = "WAREHOUSE_UPDATED")]
    WAREHOUSEUPDATED,

    #[graphql(name = "WAREHOUSE_DELETED")]
    WAREHOUSEDELETED,

    #[graphql(name = "WAREHOUSE_METADATA_UPDATED")]
    WAREHOUSEMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CREATED")]
    VOUCHERCREATED,

    #[graphql(name = "VOUCHER_UPDATED")]
    VOUCHERUPDATED,

    #[graphql(name = "VOUCHER_DELETED")]
    VOUCHERDELETED,

    #[graphql(name = "VOUCHER_CODES_CREATED")]
    VOUCHERCODESCREATED,

    #[graphql(name = "VOUCHER_CODES_DELETED")]
    VOUCHERCODESDELETED,

    #[graphql(name = "VOUCHER_METADATA_UPDATED")]
    VOUCHERMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CODE_EXPORT_COMPLETED")]
    VOUCHERCODEEXPORTCOMPLETED,

    #[graphql(name = "OBSERVABILITY")]
    OBSERVABILITY,

    #[graphql(name = "THUMBNAIL_CREATED")]
    THUMBNAILCREATED,

    #[graphql(name = "SHOP_METADATA_UPDATED")]
    SHOPMETADATAUPDATED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookEventTypeEnum {

    #[graphql(name = "ANY_EVENTS")]
    ANYEVENTS,

    #[graphql(name = "ACCOUNT_CONFIRMATION_REQUESTED")]
    ACCOUNTCONFIRMATIONREQUESTED,

    #[graphql(name = "ACCOUNT_CHANGE_EMAIL_REQUESTED")]
    ACCOUNTCHANGEEMAILREQUESTED,

    #[graphql(name = "ACCOUNT_EMAIL_CHANGED")]
    ACCOUNTEMAILCHANGED,

    #[graphql(name = "ACCOUNT_SET_PASSWORD_REQUESTED")]
    ACCOUNTSETPASSWORDREQUESTED,

    #[graphql(name = "ACCOUNT_CONFIRMED")]
    ACCOUNTCONFIRMED,

    #[graphql(name = "ACCOUNT_DELETE_REQUESTED")]
    ACCOUNTDELETEREQUESTED,

    #[graphql(name = "ACCOUNT_DELETED")]
    ACCOUNTDELETED,

    #[graphql(name = "ADDRESS_CREATED")]
    ADDRESSCREATED,

    #[graphql(name = "ADDRESS_UPDATED")]
    ADDRESSUPDATED,

    #[graphql(name = "ADDRESS_DELETED")]
    ADDRESSDELETED,

    #[graphql(name = "APP_INSTALLED")]
    APPINSTALLED,

    #[graphql(name = "APP_UPDATED")]
    APPUPDATED,

    #[graphql(name = "APP_DELETED")]
    APPDELETED,

    #[graphql(name = "APP_STATUS_CHANGED")]
    APPSTATUSCHANGED,

    #[graphql(name = "ATTRIBUTE_CREATED")]
    ATTRIBUTECREATED,

    #[graphql(name = "ATTRIBUTE_UPDATED")]
    ATTRIBUTEUPDATED,

    #[graphql(name = "ATTRIBUTE_DELETED")]
    ATTRIBUTEDELETED,

    #[graphql(name = "ATTRIBUTE_VALUE_CREATED")]
    ATTRIBUTEVALUECREATED,

    #[graphql(name = "ATTRIBUTE_VALUE_UPDATED")]
    ATTRIBUTEVALUEUPDATED,

    #[graphql(name = "ATTRIBUTE_VALUE_DELETED")]
    ATTRIBUTEVALUEDELETED,

    #[graphql(name = "CATEGORY_CREATED")]
    CATEGORYCREATED,

    #[graphql(name = "CATEGORY_UPDATED")]
    CATEGORYUPDATED,

    #[graphql(name = "CATEGORY_DELETED")]
    CATEGORYDELETED,

    #[graphql(name = "CHANNEL_CREATED")]
    CHANNELCREATED,

    #[graphql(name = "CHANNEL_UPDATED")]
    CHANNELUPDATED,

    #[graphql(name = "CHANNEL_DELETED")]
    CHANNELDELETED,

    #[graphql(name = "CHANNEL_STATUS_CHANGED")]
    CHANNELSTATUSCHANGED,

    #[graphql(name = "CHANNEL_METADATA_UPDATED")]
    CHANNELMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_CREATED")]
    GIFTCARDCREATED,

    #[graphql(name = "GIFT_CARD_UPDATED")]
    GIFTCARDUPDATED,

    #[graphql(name = "GIFT_CARD_DELETED")]
    GIFTCARDDELETED,

    #[graphql(name = "GIFT_CARD_SENT")]
    GIFTCARDSENT,

    #[graphql(name = "GIFT_CARD_STATUS_CHANGED")]
    GIFTCARDSTATUSCHANGED,

    #[graphql(name = "GIFT_CARD_METADATA_UPDATED")]
    GIFTCARDMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_EXPORT_COMPLETED")]
    GIFTCARDEXPORTCOMPLETED,

    #[graphql(name = "MENU_CREATED")]
    MENUCREATED,

    #[graphql(name = "MENU_UPDATED")]
    MENUUPDATED,

    #[graphql(name = "MENU_DELETED")]
    MENUDELETED,

    #[graphql(name = "MENU_ITEM_CREATED")]
    MENUITEMCREATED,

    #[graphql(name = "MENU_ITEM_UPDATED")]
    MENUITEMUPDATED,

    #[graphql(name = "MENU_ITEM_DELETED")]
    MENUITEMDELETED,

    #[graphql(name = "ORDER_CREATED")]
    ORDERCREATED,

    #[graphql(name = "ORDER_CONFIRMED")]
    ORDERCONFIRMED,

    #[graphql(name = "ORDER_PAID")]
    ORDERPAID,

    #[graphql(name = "ORDER_FULLY_PAID")]
    ORDERFULLYPAID,

    #[graphql(name = "ORDER_REFUNDED")]
    ORDERREFUNDED,

    #[graphql(name = "ORDER_FULLY_REFUNDED")]
    ORDERFULLYREFUNDED,

    #[graphql(name = "ORDER_UPDATED")]
    ORDERUPDATED,

    #[graphql(name = "ORDER_CANCELLED")]
    ORDERCANCELLED,

    #[graphql(name = "ORDER_EXPIRED")]
    ORDEREXPIRED,

    #[graphql(name = "ORDER_FULFILLED")]
    ORDERFULFILLED,

    #[graphql(name = "ORDER_METADATA_UPDATED")]
    ORDERMETADATAUPDATED,

    #[graphql(name = "ORDER_BULK_CREATED")]
    ORDERBULKCREATED,

    #[graphql(name = "FULFILLMENT_CREATED")]
    FULFILLMENTCREATED,

    #[graphql(name = "FULFILLMENT_CANCELED")]
    FULFILLMENTCANCELED,

    #[graphql(name = "FULFILLMENT_APPROVED")]
    FULFILLMENTAPPROVED,

    #[graphql(name = "FULFILLMENT_METADATA_UPDATED")]
    FULFILLMENTMETADATAUPDATED,

    #[graphql(name = "FULFILLMENT_TRACKING_NUMBER_UPDATED")]
    FULFILLMENTTRACKINGNUMBERUPDATED,

    #[graphql(name = "DRAFT_ORDER_CREATED")]
    DRAFTORDERCREATED,

    #[graphql(name = "DRAFT_ORDER_UPDATED")]
    DRAFTORDERUPDATED,

    #[graphql(name = "DRAFT_ORDER_DELETED")]
    DRAFTORDERDELETED,

    #[graphql(name = "SALE_CREATED")]
    SALECREATED,

    #[graphql(name = "SALE_UPDATED")]
    SALEUPDATED,

    #[graphql(name = "SALE_DELETED")]
    SALEDELETED,

    #[graphql(name = "SALE_TOGGLE")]
    SALETOGGLE,

    #[graphql(name = "PROMOTION_CREATED")]
    PROMOTIONCREATED,

    #[graphql(name = "PROMOTION_UPDATED")]
    PROMOTIONUPDATED,

    #[graphql(name = "PROMOTION_DELETED")]
    PROMOTIONDELETED,

    #[graphql(name = "PROMOTION_STARTED")]
    PROMOTIONSTARTED,

    #[graphql(name = "PROMOTION_ENDED")]
    PROMOTIONENDED,

    #[graphql(name = "PROMOTION_RULE_CREATED")]
    PROMOTIONRULECREATED,

    #[graphql(name = "PROMOTION_RULE_UPDATED")]
    PROMOTIONRULEUPDATED,

    #[graphql(name = "PROMOTION_RULE_DELETED")]
    PROMOTIONRULEDELETED,

    #[graphql(name = "INVOICE_REQUESTED")]
    INVOICEREQUESTED,

    #[graphql(name = "INVOICE_DELETED")]
    INVOICEDELETED,

    #[graphql(name = "INVOICE_SENT")]
    INVOICESENT,

    #[graphql(name = "CUSTOMER_CREATED")]
    CUSTOMERCREATED,

    #[graphql(name = "CUSTOMER_UPDATED")]
    CUSTOMERUPDATED,

    #[graphql(name = "CUSTOMER_DELETED")]
    CUSTOMERDELETED,

    #[graphql(name = "CUSTOMER_METADATA_UPDATED")]
    CUSTOMERMETADATAUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_CREATED")]
    CUSTOMERTYPECREATED,

    #[graphql(name = "CUSTOMER_TYPE_UPDATED")]
    CUSTOMERTYPEUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_DELETED")]
    CUSTOMERTYPEDELETED,

    #[graphql(name = "COLLECTION_CREATED")]
    COLLECTIONCREATED,

    #[graphql(name = "COLLECTION_UPDATED")]
    COLLECTIONUPDATED,

    #[graphql(name = "COLLECTION_DELETED")]
    COLLECTIONDELETED,

    #[graphql(name = "COLLECTION_METADATA_UPDATED")]
    COLLECTIONMETADATAUPDATED,

    #[graphql(name = "PRODUCT_CREATED")]
    PRODUCTCREATED,

    #[graphql(name = "PRODUCT_UPDATED")]
    PRODUCTUPDATED,

    #[graphql(name = "PRODUCT_DELETED")]
    PRODUCTDELETED,

    #[graphql(name = "PRODUCT_METADATA_UPDATED")]
    PRODUCTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_EXPORT_COMPLETED")]
    PRODUCTEXPORTCOMPLETED,

    #[graphql(name = "PRODUCT_MEDIA_CREATED")]
    PRODUCTMEDIACREATED,

    #[graphql(name = "PRODUCT_MEDIA_UPDATED")]
    PRODUCTMEDIAUPDATED,

    #[graphql(name = "PRODUCT_MEDIA_DELETED")]
    PRODUCTMEDIADELETED,

    #[graphql(name = "PRODUCT_VARIANT_CREATED")]
    PRODUCTVARIANTCREATED,

    #[graphql(name = "PRODUCT_VARIANT_UPDATED")]
    PRODUCTVARIANTUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_DELETED")]
    PRODUCTVARIANTDELETED,

    #[graphql(name = "PRODUCT_VARIANT_METADATA_UPDATED")]
    PRODUCTVARIANTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK")]
    PRODUCTVARIANTOUTOFSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK")]
    PRODUCTVARIANTBACKINSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_STOCK_UPDATED")]
    PRODUCTVARIANTSTOCKUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTOUTOFSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTBACKINSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTOUTOFSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTBACKINSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_DISCOUNTED_PRICE_UPDATED")]
    PRODUCTVARIANTDISCOUNTEDPRICEUPDATED,

    #[graphql(name = "CHECKOUT_CREATED")]
    CHECKOUTCREATED,

    #[graphql(name = "CHECKOUT_UPDATED")]
    CHECKOUTUPDATED,

    #[graphql(name = "CHECKOUT_FULLY_AUTHORIZED")]
    CHECKOUTFULLYAUTHORIZED,

    #[graphql(name = "CHECKOUT_FULLY_PAID")]
    CHECKOUTFULLYPAID,

    #[graphql(name = "CHECKOUT_METADATA_UPDATED")]
    CHECKOUTMETADATAUPDATED,

    #[graphql(name = "NOTIFY_USER")]
    NOTIFYUSER,

    #[graphql(name = "PAGE_CREATED")]
    PAGECREATED,

    #[graphql(name = "PAGE_UPDATED")]
    PAGEUPDATED,

    #[graphql(name = "PAGE_DELETED")]
    PAGEDELETED,

    #[graphql(name = "PAGE_TYPE_CREATED")]
    PAGETYPECREATED,

    #[graphql(name = "PAGE_TYPE_UPDATED")]
    PAGETYPEUPDATED,

    #[graphql(name = "PAGE_TYPE_DELETED")]
    PAGETYPEDELETED,

    #[graphql(name = "PERMISSION_GROUP_CREATED")]
    PERMISSIONGROUPCREATED,

    #[graphql(name = "PERMISSION_GROUP_UPDATED")]
    PERMISSIONGROUPUPDATED,

    #[graphql(name = "PERMISSION_GROUP_DELETED")]
    PERMISSIONGROUPDELETED,

    #[graphql(name = "SHIPPING_PRICE_CREATED")]
    SHIPPINGPRICECREATED,

    #[graphql(name = "SHIPPING_PRICE_UPDATED")]
    SHIPPINGPRICEUPDATED,

    #[graphql(name = "SHIPPING_PRICE_DELETED")]
    SHIPPINGPRICEDELETED,

    #[graphql(name = "SHIPPING_ZONE_CREATED")]
    SHIPPINGZONECREATED,

    #[graphql(name = "SHIPPING_ZONE_UPDATED")]
    SHIPPINGZONEUPDATED,

    #[graphql(name = "SHIPPING_ZONE_DELETED")]
    SHIPPINGZONEDELETED,

    #[graphql(name = "SHIPPING_ZONE_METADATA_UPDATED")]
    SHIPPINGZONEMETADATAUPDATED,

    #[graphql(name = "STAFF_CREATED")]
    STAFFCREATED,

    #[graphql(name = "STAFF_UPDATED")]
    STAFFUPDATED,

    #[graphql(name = "STAFF_DELETED")]
    STAFFDELETED,

    #[graphql(name = "STAFF_SET_PASSWORD_REQUESTED")]
    STAFFSETPASSWORDREQUESTED,

    #[graphql(name = "TRANSACTION_ITEM_METADATA_UPDATED")]
    TRANSACTIONITEMMETADATAUPDATED,

    #[graphql(name = "TRANSLATION_CREATED")]
    TRANSLATIONCREATED,

    #[graphql(name = "TRANSLATION_UPDATED")]
    TRANSLATIONUPDATED,

    #[graphql(name = "WAREHOUSE_CREATED")]
    WAREHOUSECREATED,

    #[graphql(name = "WAREHOUSE_UPDATED")]
    WAREHOUSEUPDATED,

    #[graphql(name = "WAREHOUSE_DELETED")]
    WAREHOUSEDELETED,

    #[graphql(name = "WAREHOUSE_METADATA_UPDATED")]
    WAREHOUSEMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CREATED")]
    VOUCHERCREATED,

    #[graphql(name = "VOUCHER_UPDATED")]
    VOUCHERUPDATED,

    #[graphql(name = "VOUCHER_DELETED")]
    VOUCHERDELETED,

    #[graphql(name = "VOUCHER_CODES_CREATED")]
    VOUCHERCODESCREATED,

    #[graphql(name = "VOUCHER_CODES_DELETED")]
    VOUCHERCODESDELETED,

    #[graphql(name = "VOUCHER_METADATA_UPDATED")]
    VOUCHERMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CODE_EXPORT_COMPLETED")]
    VOUCHERCODEEXPORTCOMPLETED,

    #[graphql(name = "OBSERVABILITY")]
    OBSERVABILITY,

    #[graphql(name = "THUMBNAIL_CREATED")]
    THUMBNAILCREATED,

    #[graphql(name = "SHOP_METADATA_UPDATED")]
    SHOPMETADATAUPDATED,

    #[graphql(name = "PAYMENT_LIST_GATEWAYS")]
    PAYMENTLISTGATEWAYS,

    #[graphql(name = "PAYMENT_AUTHORIZE")]
    PAYMENTAUTHORIZE,

    #[graphql(name = "PAYMENT_CAPTURE")]
    PAYMENTCAPTURE,

    #[graphql(name = "PAYMENT_REFUND")]
    PAYMENTREFUND,

    #[graphql(name = "PAYMENT_VOID")]
    PAYMENTVOID,

    #[graphql(name = "PAYMENT_CONFIRM")]
    PAYMENTCONFIRM,

    #[graphql(name = "PAYMENT_PROCESS")]
    PAYMENTPROCESS,

    #[graphql(name = "CHECKOUT_CALCULATE_TAXES")]
    CHECKOUTCALCULATETAXES,

    #[graphql(name = "ORDER_CALCULATE_TAXES")]
    ORDERCALCULATETAXES,

    #[graphql(name = "TRANSACTION_CHARGE_REQUESTED")]
    TRANSACTIONCHARGEREQUESTED,

    #[graphql(name = "TRANSACTION_REFUND_REQUESTED")]
    TRANSACTIONREFUNDREQUESTED,

    #[graphql(name = "TRANSACTION_CANCELATION_REQUESTED")]
    TRANSACTIONCANCELATIONREQUESTED,

    #[graphql(name = "SHIPPING_LIST_METHODS_FOR_CHECKOUT")]
    SHIPPINGLISTMETHODSFORCHECKOUT,

    #[graphql(name = "CHECKOUT_FILTER_SHIPPING_METHODS")]
    CHECKOUTFILTERSHIPPINGMETHODS,

    #[graphql(name = "ORDER_FILTER_SHIPPING_METHODS")]
    ORDERFILTERSHIPPINGMETHODS,

    #[graphql(name = "PAYMENT_GATEWAY_INITIALIZE_SESSION")]
    PAYMENTGATEWAYINITIALIZESESSION,

    #[graphql(name = "TRANSACTION_INITIALIZE_SESSION")]
    TRANSACTIONINITIALIZESESSION,

    #[graphql(name = "TRANSACTION_PROCESS_SESSION")]
    TRANSACTIONPROCESSSESSION,

    #[graphql(name = "LIST_STORED_PAYMENT_METHODS")]
    LISTSTOREDPAYMENTMETHODS,

    #[graphql(name = "STORED_PAYMENT_METHOD_DELETE_REQUESTED")]
    STOREDPAYMENTMETHODDELETEREQUESTED,

    #[graphql(name = "PAYMENT_GATEWAY_INITIALIZE_TOKENIZATION_SESSION")]
    PAYMENTGATEWAYINITIALIZETOKENIZATIONSESSION,

    #[graphql(name = "PAYMENT_METHOD_INITIALIZE_TOKENIZATION_SESSION")]
    PAYMENTMETHODINITIALIZETOKENIZATIONSESSION,

    #[graphql(name = "PAYMENT_METHOD_PROCESS_TOKENIZATION_SESSION")]
    PAYMENTMETHODPROCESSTOKENIZATIONSESSION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookEventTypeSyncEnum {

    #[graphql(name = "PAYMENT_LIST_GATEWAYS")]
    PAYMENTLISTGATEWAYS,

    #[graphql(name = "PAYMENT_AUTHORIZE")]
    PAYMENTAUTHORIZE,

    #[graphql(name = "PAYMENT_CAPTURE")]
    PAYMENTCAPTURE,

    #[graphql(name = "PAYMENT_REFUND")]
    PAYMENTREFUND,

    #[graphql(name = "PAYMENT_VOID")]
    PAYMENTVOID,

    #[graphql(name = "PAYMENT_CONFIRM")]
    PAYMENTCONFIRM,

    #[graphql(name = "PAYMENT_PROCESS")]
    PAYMENTPROCESS,

    #[graphql(name = "CHECKOUT_CALCULATE_TAXES")]
    CHECKOUTCALCULATETAXES,

    #[graphql(name = "ORDER_CALCULATE_TAXES")]
    ORDERCALCULATETAXES,

    #[graphql(name = "TRANSACTION_CHARGE_REQUESTED")]
    TRANSACTIONCHARGEREQUESTED,

    #[graphql(name = "TRANSACTION_REFUND_REQUESTED")]
    TRANSACTIONREFUNDREQUESTED,

    #[graphql(name = "TRANSACTION_CANCELATION_REQUESTED")]
    TRANSACTIONCANCELATIONREQUESTED,

    #[graphql(name = "SHIPPING_LIST_METHODS_FOR_CHECKOUT")]
    SHIPPINGLISTMETHODSFORCHECKOUT,

    #[graphql(name = "CHECKOUT_FILTER_SHIPPING_METHODS")]
    CHECKOUTFILTERSHIPPINGMETHODS,

    #[graphql(name = "ORDER_FILTER_SHIPPING_METHODS")]
    ORDERFILTERSHIPPINGMETHODS,

    #[graphql(name = "PAYMENT_GATEWAY_INITIALIZE_SESSION")]
    PAYMENTGATEWAYINITIALIZESESSION,

    #[graphql(name = "TRANSACTION_INITIALIZE_SESSION")]
    TRANSACTIONINITIALIZESESSION,

    #[graphql(name = "TRANSACTION_PROCESS_SESSION")]
    TRANSACTIONPROCESSSESSION,

    #[graphql(name = "LIST_STORED_PAYMENT_METHODS")]
    LISTSTOREDPAYMENTMETHODS,

    #[graphql(name = "STORED_PAYMENT_METHOD_DELETE_REQUESTED")]
    STOREDPAYMENTMETHODDELETEREQUESTED,

    #[graphql(name = "PAYMENT_GATEWAY_INITIALIZE_TOKENIZATION_SESSION")]
    PAYMENTGATEWAYINITIALIZETOKENIZATIONSESSION,

    #[graphql(name = "PAYMENT_METHOD_INITIALIZE_TOKENIZATION_SESSION")]
    PAYMENTMETHODINITIALIZETOKENIZATIONSESSION,

    #[graphql(name = "PAYMENT_METHOD_PROCESS_TOKENIZATION_SESSION")]
    PAYMENTMETHODPROCESSTOKENIZATIONSESSION,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
#[graphql(name = "WebhookPayloadGenerationEnum")]
pub enum WebhookPayloadGenerationEnum {

    #[graphql(name = "DEFERRED")]
    DEFERRED,

    #[graphql(name = "IMMEDIATE")]
    IMMEDIATE,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookSampleEventTypeEnum {

    #[graphql(name = "ACCOUNT_CONFIRMATION_REQUESTED")]
    ACCOUNTCONFIRMATIONREQUESTED,

    #[graphql(name = "ACCOUNT_CHANGE_EMAIL_REQUESTED")]
    ACCOUNTCHANGEEMAILREQUESTED,

    #[graphql(name = "ACCOUNT_EMAIL_CHANGED")]
    ACCOUNTEMAILCHANGED,

    #[graphql(name = "ACCOUNT_SET_PASSWORD_REQUESTED")]
    ACCOUNTSETPASSWORDREQUESTED,

    #[graphql(name = "ACCOUNT_CONFIRMED")]
    ACCOUNTCONFIRMED,

    #[graphql(name = "ACCOUNT_DELETE_REQUESTED")]
    ACCOUNTDELETEREQUESTED,

    #[graphql(name = "ACCOUNT_DELETED")]
    ACCOUNTDELETED,

    #[graphql(name = "ADDRESS_CREATED")]
    ADDRESSCREATED,

    #[graphql(name = "ADDRESS_UPDATED")]
    ADDRESSUPDATED,

    #[graphql(name = "ADDRESS_DELETED")]
    ADDRESSDELETED,

    #[graphql(name = "APP_INSTALLED")]
    APPINSTALLED,

    #[graphql(name = "APP_UPDATED")]
    APPUPDATED,

    #[graphql(name = "APP_DELETED")]
    APPDELETED,

    #[graphql(name = "APP_STATUS_CHANGED")]
    APPSTATUSCHANGED,

    #[graphql(name = "ATTRIBUTE_CREATED")]
    ATTRIBUTECREATED,

    #[graphql(name = "ATTRIBUTE_UPDATED")]
    ATTRIBUTEUPDATED,

    #[graphql(name = "ATTRIBUTE_DELETED")]
    ATTRIBUTEDELETED,

    #[graphql(name = "ATTRIBUTE_VALUE_CREATED")]
    ATTRIBUTEVALUECREATED,

    #[graphql(name = "ATTRIBUTE_VALUE_UPDATED")]
    ATTRIBUTEVALUEUPDATED,

    #[graphql(name = "ATTRIBUTE_VALUE_DELETED")]
    ATTRIBUTEVALUEDELETED,

    #[graphql(name = "CATEGORY_CREATED")]
    CATEGORYCREATED,

    #[graphql(name = "CATEGORY_UPDATED")]
    CATEGORYUPDATED,

    #[graphql(name = "CATEGORY_DELETED")]
    CATEGORYDELETED,

    #[graphql(name = "CHANNEL_CREATED")]
    CHANNELCREATED,

    #[graphql(name = "CHANNEL_UPDATED")]
    CHANNELUPDATED,

    #[graphql(name = "CHANNEL_DELETED")]
    CHANNELDELETED,

    #[graphql(name = "CHANNEL_STATUS_CHANGED")]
    CHANNELSTATUSCHANGED,

    #[graphql(name = "CHANNEL_METADATA_UPDATED")]
    CHANNELMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_CREATED")]
    GIFTCARDCREATED,

    #[graphql(name = "GIFT_CARD_UPDATED")]
    GIFTCARDUPDATED,

    #[graphql(name = "GIFT_CARD_DELETED")]
    GIFTCARDDELETED,

    #[graphql(name = "GIFT_CARD_SENT")]
    GIFTCARDSENT,

    #[graphql(name = "GIFT_CARD_STATUS_CHANGED")]
    GIFTCARDSTATUSCHANGED,

    #[graphql(name = "GIFT_CARD_METADATA_UPDATED")]
    GIFTCARDMETADATAUPDATED,

    #[graphql(name = "GIFT_CARD_EXPORT_COMPLETED")]
    GIFTCARDEXPORTCOMPLETED,

    #[graphql(name = "MENU_CREATED")]
    MENUCREATED,

    #[graphql(name = "MENU_UPDATED")]
    MENUUPDATED,

    #[graphql(name = "MENU_DELETED")]
    MENUDELETED,

    #[graphql(name = "MENU_ITEM_CREATED")]
    MENUITEMCREATED,

    #[graphql(name = "MENU_ITEM_UPDATED")]
    MENUITEMUPDATED,

    #[graphql(name = "MENU_ITEM_DELETED")]
    MENUITEMDELETED,

    #[graphql(name = "ORDER_CREATED")]
    ORDERCREATED,

    #[graphql(name = "ORDER_CONFIRMED")]
    ORDERCONFIRMED,

    #[graphql(name = "ORDER_PAID")]
    ORDERPAID,

    #[graphql(name = "ORDER_FULLY_PAID")]
    ORDERFULLYPAID,

    #[graphql(name = "ORDER_REFUNDED")]
    ORDERREFUNDED,

    #[graphql(name = "ORDER_FULLY_REFUNDED")]
    ORDERFULLYREFUNDED,

    #[graphql(name = "ORDER_UPDATED")]
    ORDERUPDATED,

    #[graphql(name = "ORDER_CANCELLED")]
    ORDERCANCELLED,

    #[graphql(name = "ORDER_EXPIRED")]
    ORDEREXPIRED,

    #[graphql(name = "ORDER_FULFILLED")]
    ORDERFULFILLED,

    #[graphql(name = "ORDER_METADATA_UPDATED")]
    ORDERMETADATAUPDATED,

    #[graphql(name = "ORDER_BULK_CREATED")]
    ORDERBULKCREATED,

    #[graphql(name = "FULFILLMENT_CREATED")]
    FULFILLMENTCREATED,

    #[graphql(name = "FULFILLMENT_CANCELED")]
    FULFILLMENTCANCELED,

    #[graphql(name = "FULFILLMENT_APPROVED")]
    FULFILLMENTAPPROVED,

    #[graphql(name = "FULFILLMENT_METADATA_UPDATED")]
    FULFILLMENTMETADATAUPDATED,

    #[graphql(name = "FULFILLMENT_TRACKING_NUMBER_UPDATED")]
    FULFILLMENTTRACKINGNUMBERUPDATED,

    #[graphql(name = "DRAFT_ORDER_CREATED")]
    DRAFTORDERCREATED,

    #[graphql(name = "DRAFT_ORDER_UPDATED")]
    DRAFTORDERUPDATED,

    #[graphql(name = "DRAFT_ORDER_DELETED")]
    DRAFTORDERDELETED,

    #[graphql(name = "SALE_CREATED")]
    SALECREATED,

    #[graphql(name = "SALE_UPDATED")]
    SALEUPDATED,

    #[graphql(name = "SALE_DELETED")]
    SALEDELETED,

    #[graphql(name = "SALE_TOGGLE")]
    SALETOGGLE,

    #[graphql(name = "PROMOTION_CREATED")]
    PROMOTIONCREATED,

    #[graphql(name = "PROMOTION_UPDATED")]
    PROMOTIONUPDATED,

    #[graphql(name = "PROMOTION_DELETED")]
    PROMOTIONDELETED,

    #[graphql(name = "PROMOTION_STARTED")]
    PROMOTIONSTARTED,

    #[graphql(name = "PROMOTION_ENDED")]
    PROMOTIONENDED,

    #[graphql(name = "PROMOTION_RULE_CREATED")]
    PROMOTIONRULECREATED,

    #[graphql(name = "PROMOTION_RULE_UPDATED")]
    PROMOTIONRULEUPDATED,

    #[graphql(name = "PROMOTION_RULE_DELETED")]
    PROMOTIONRULEDELETED,

    #[graphql(name = "INVOICE_REQUESTED")]
    INVOICEREQUESTED,

    #[graphql(name = "INVOICE_DELETED")]
    INVOICEDELETED,

    #[graphql(name = "INVOICE_SENT")]
    INVOICESENT,

    #[graphql(name = "CUSTOMER_CREATED")]
    CUSTOMERCREATED,

    #[graphql(name = "CUSTOMER_UPDATED")]
    CUSTOMERUPDATED,

    #[graphql(name = "CUSTOMER_DELETED")]
    CUSTOMERDELETED,

    #[graphql(name = "CUSTOMER_METADATA_UPDATED")]
    CUSTOMERMETADATAUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_CREATED")]
    CUSTOMERTYPECREATED,

    #[graphql(name = "CUSTOMER_TYPE_UPDATED")]
    CUSTOMERTYPEUPDATED,

    #[graphql(name = "CUSTOMER_TYPE_DELETED")]
    CUSTOMERTYPEDELETED,

    #[graphql(name = "COLLECTION_CREATED")]
    COLLECTIONCREATED,

    #[graphql(name = "COLLECTION_UPDATED")]
    COLLECTIONUPDATED,

    #[graphql(name = "COLLECTION_DELETED")]
    COLLECTIONDELETED,

    #[graphql(name = "COLLECTION_METADATA_UPDATED")]
    COLLECTIONMETADATAUPDATED,

    #[graphql(name = "PRODUCT_CREATED")]
    PRODUCTCREATED,

    #[graphql(name = "PRODUCT_UPDATED")]
    PRODUCTUPDATED,

    #[graphql(name = "PRODUCT_DELETED")]
    PRODUCTDELETED,

    #[graphql(name = "PRODUCT_METADATA_UPDATED")]
    PRODUCTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_EXPORT_COMPLETED")]
    PRODUCTEXPORTCOMPLETED,

    #[graphql(name = "PRODUCT_MEDIA_CREATED")]
    PRODUCTMEDIACREATED,

    #[graphql(name = "PRODUCT_MEDIA_UPDATED")]
    PRODUCTMEDIAUPDATED,

    #[graphql(name = "PRODUCT_MEDIA_DELETED")]
    PRODUCTMEDIADELETED,

    #[graphql(name = "PRODUCT_VARIANT_CREATED")]
    PRODUCTVARIANTCREATED,

    #[graphql(name = "PRODUCT_VARIANT_UPDATED")]
    PRODUCTVARIANTUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_DELETED")]
    PRODUCTVARIANTDELETED,

    #[graphql(name = "PRODUCT_VARIANT_METADATA_UPDATED")]
    PRODUCTVARIANTMETADATAUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK")]
    PRODUCTVARIANTOUTOFSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK")]
    PRODUCTVARIANTBACKINSTOCK,

    #[graphql(name = "PRODUCT_VARIANT_STOCK_UPDATED")]
    PRODUCTVARIANTSTOCKUPDATED,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTOUTOFSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_IN_CHANNEL")]
    PRODUCTVARIANTBACKINSTOCKINCHANNEL,

    #[graphql(name = "PRODUCT_VARIANT_OUT_OF_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTOUTOFSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_BACK_IN_STOCK_FOR_CLICK_AND_COLLECT")]
    PRODUCTVARIANTBACKINSTOCKFORCLICKANDCOLLECT,

    #[graphql(name = "PRODUCT_VARIANT_DISCOUNTED_PRICE_UPDATED")]
    PRODUCTVARIANTDISCOUNTEDPRICEUPDATED,

    #[graphql(name = "CHECKOUT_CREATED")]
    CHECKOUTCREATED,

    #[graphql(name = "CHECKOUT_UPDATED")]
    CHECKOUTUPDATED,

    #[graphql(name = "CHECKOUT_FULLY_AUTHORIZED")]
    CHECKOUTFULLYAUTHORIZED,

    #[graphql(name = "CHECKOUT_FULLY_PAID")]
    CHECKOUTFULLYPAID,

    #[graphql(name = "CHECKOUT_METADATA_UPDATED")]
    CHECKOUTMETADATAUPDATED,

    #[graphql(name = "NOTIFY_USER")]
    NOTIFYUSER,

    #[graphql(name = "PAGE_CREATED")]
    PAGECREATED,

    #[graphql(name = "PAGE_UPDATED")]
    PAGEUPDATED,

    #[graphql(name = "PAGE_DELETED")]
    PAGEDELETED,

    #[graphql(name = "PAGE_TYPE_CREATED")]
    PAGETYPECREATED,

    #[graphql(name = "PAGE_TYPE_UPDATED")]
    PAGETYPEUPDATED,

    #[graphql(name = "PAGE_TYPE_DELETED")]
    PAGETYPEDELETED,

    #[graphql(name = "PERMISSION_GROUP_CREATED")]
    PERMISSIONGROUPCREATED,

    #[graphql(name = "PERMISSION_GROUP_UPDATED")]
    PERMISSIONGROUPUPDATED,

    #[graphql(name = "PERMISSION_GROUP_DELETED")]
    PERMISSIONGROUPDELETED,

    #[graphql(name = "SHIPPING_PRICE_CREATED")]
    SHIPPINGPRICECREATED,

    #[graphql(name = "SHIPPING_PRICE_UPDATED")]
    SHIPPINGPRICEUPDATED,

    #[graphql(name = "SHIPPING_PRICE_DELETED")]
    SHIPPINGPRICEDELETED,

    #[graphql(name = "SHIPPING_ZONE_CREATED")]
    SHIPPINGZONECREATED,

    #[graphql(name = "SHIPPING_ZONE_UPDATED")]
    SHIPPINGZONEUPDATED,

    #[graphql(name = "SHIPPING_ZONE_DELETED")]
    SHIPPINGZONEDELETED,

    #[graphql(name = "SHIPPING_ZONE_METADATA_UPDATED")]
    SHIPPINGZONEMETADATAUPDATED,

    #[graphql(name = "STAFF_CREATED")]
    STAFFCREATED,

    #[graphql(name = "STAFF_UPDATED")]
    STAFFUPDATED,

    #[graphql(name = "STAFF_DELETED")]
    STAFFDELETED,

    #[graphql(name = "STAFF_SET_PASSWORD_REQUESTED")]
    STAFFSETPASSWORDREQUESTED,

    #[graphql(name = "TRANSACTION_ITEM_METADATA_UPDATED")]
    TRANSACTIONITEMMETADATAUPDATED,

    #[graphql(name = "TRANSLATION_CREATED")]
    TRANSLATIONCREATED,

    #[graphql(name = "TRANSLATION_UPDATED")]
    TRANSLATIONUPDATED,

    #[graphql(name = "WAREHOUSE_CREATED")]
    WAREHOUSECREATED,

    #[graphql(name = "WAREHOUSE_UPDATED")]
    WAREHOUSEUPDATED,

    #[graphql(name = "WAREHOUSE_DELETED")]
    WAREHOUSEDELETED,

    #[graphql(name = "WAREHOUSE_METADATA_UPDATED")]
    WAREHOUSEMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CREATED")]
    VOUCHERCREATED,

    #[graphql(name = "VOUCHER_UPDATED")]
    VOUCHERUPDATED,

    #[graphql(name = "VOUCHER_DELETED")]
    VOUCHERDELETED,

    #[graphql(name = "VOUCHER_CODES_CREATED")]
    VOUCHERCODESCREATED,

    #[graphql(name = "VOUCHER_CODES_DELETED")]
    VOUCHERCODESDELETED,

    #[graphql(name = "VOUCHER_METADATA_UPDATED")]
    VOUCHERMETADATAUPDATED,

    #[graphql(name = "VOUCHER_CODE_EXPORT_COMPLETED")]
    VOUCHERCODEEXPORTCOMPLETED,

    #[graphql(name = "OBSERVABILITY")]
    OBSERVABILITY,

    #[graphql(name = "THUMBNAIL_CREATED")]
    THUMBNAILCREATED,

    #[graphql(name = "SHOP_METADATA_UPDATED")]
    SHOPMETADATAUPDATED,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WebhookTriggerErrorCode {

    #[graphql(name = "GRAPHQL_ERROR")]
    GRAPHQLERROR,

    #[graphql(name = "NOT_FOUND")]
    NOTFOUND,

    #[graphql(name = "INVALID_ID")]
    INVALIDID,

    #[graphql(name = "MISSING_PERMISSION")]
    MISSINGPERMISSION,

    #[graphql(name = "TYPE_NOT_SUPPORTED")]
    TYPENOTSUPPORTED,

    #[graphql(name = "SYNTAX")]
    SYNTAX,

    #[graphql(name = "MISSING_SUBSCRIPTION")]
    MISSINGSUBSCRIPTION,

    #[graphql(name = "UNABLE_TO_PARSE")]
    UNABLETOPARSE,

    #[graphql(name = "MISSING_QUERY")]
    MISSINGQUERY,

    #[graphql(name = "MISSING_EVENT")]
    MISSINGEVENT,

}


#[derive(Enum, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeightUnitsEnum {

    #[graphql(name = "G")]
    G,

    #[graphql(name = "LB")]
    LB,

    #[graphql(name = "OZ")]
    OZ,

    #[graphql(name = "KG")]
    KG,

    #[graphql(name = "TONNE")]
    TONNE,

}

