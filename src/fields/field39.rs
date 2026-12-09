use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 39M: Payment Clearing Centre**
///
/// Specifies the place of clearing for offshore currency trades. Must not be
/// used for trades that settle onshore.
///
/// **Format:** `2!a` (Country Code, valid ISO country code - T73)
///
/// **Example:**
/// ```text
/// :39M:HK
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field39M {
    /// ISO country code (2!a)
    pub country_code: String,
}

impl SwiftField for Field39M {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() != 2 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 39M country code must be exactly 2 characters, found {}",
                    input.len()
                ),
            });
        }
        if !input.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(ParseError::InvalidFormat {
                message: "Field 39M country code must be uppercase letters (T73)".to_string(),
            });
        }
        Ok(Field39M {
            country_code: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":39M:{}", self.country_code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field39m_parse() {
        let field = Field39M::parse("HK").unwrap();
        assert_eq!(field.country_code, "HK");

        assert!(Field39M::parse("H").is_err());
        assert!(Field39M::parse("HKH").is_err());
        assert!(Field39M::parse("hK").is_err());
        assert!(Field39M::parse("12").is_err());
    }

    #[test]
    fn test_field39m_to_swift_string() {
        let field = Field39M {
            country_code: "HK".to_string(),
        };
        assert_eq!(field.to_swift_string(), ":39M:HK");
    }
}
