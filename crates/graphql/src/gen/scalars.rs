//! GraphQL custom scalar types.

use async_graphql::*;

macro_rules! gen_string_scalar {
    ($rust:ident, $gql:literal) => {
        #[derive(Clone, Debug)]
        pub struct $rust(pub String);
        #[Scalar(name = $gql)]
        impl ScalarType for $rust {
            fn parse(value: Value) -> InputValueResult<Self> {
                match &value { Value::String(s) => Ok($rust(s.clone())), Value::Number(n) => Ok($rust(n.to_string())), Value::Null => Ok($rust(String::new())), _ => Err(InputValueError::expected_type(value)), }
            }
            fn to_value(&self) -> Value { Value::String(self.0.clone()) }
        }
    };
}

gen_string_scalar!(GenDecimal, "Decimal");
gen_string_scalar!(GenPositiveDecimal, "PositiveDecimal");
gen_string_scalar!(GenJSONString, "JSONString");

#[derive(Clone, Debug)]
pub struct GenWeightScalar(pub String);

#[Scalar(name = "WeightScalar")]
impl ScalarType for GenWeightScalar {
    fn parse(value: Value) -> InputValueResult<Self> {
        match &value { Value::String(s) => Ok(GenWeightScalar(s.clone())), Value::Number(n) => Ok(GenWeightScalar(n.to_string())), Value::Null => Ok(GenWeightScalar(String::new())), _ => Err(InputValueError::expected_type(value)), }
    }
    fn to_value(&self) -> Value { Value::String(self.0.clone()) }
}
