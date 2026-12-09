use super::swift_utils::parse_swift_digits;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 16A: Number of Settlements**
///
/// Specifies the total number of settlements in sequence D (split settlement)
/// and serves as the end-of-split-settlements marker for the repetitions.
///
/// **Format:** `5n` (Number)
/// **Constraints:** Must equal the number of repetitions in sequence D (D96) -
/// validated at message level.
///
/// **Example:**
/// ```text
/// :16A:2
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field16A {
    /// Number of settlements (up to 5 digits)
    pub number: u32,
}

impl SwiftField for Field16A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() || input.len() > 5 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 16A number must be 1 to 5 digits, found {}",
                    input.len()
                ),
            });
        }
        let digits = parse_swift_digits(input, "Field 16A number")?;
        let number: u32 = digits.parse().map_err(|_| ParseError::InvalidFormat {
            message: "Field 16A number must be numeric".to_string(),
        })?;
        Ok(Field16A { number })
    }

    fn to_swift_string(&self) -> String {
        format!(":16A:{}", self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field16a_parse() {
        let field = Field16A::parse("2").unwrap();
        assert_eq!(field.number, 2);

        let field = Field16A::parse("100").unwrap();
        assert_eq!(field.number, 100);

        // 6 digits is too long
        assert!(Field16A::parse("123456").is_err());

        // Non-numeric
        assert!(Field16A::parse("ABC").is_err());
        assert!(Field16A::parse("").is_err());
    }

    #[test]
    fn test_field16a_to_swift_string() {
        let field = Field16A { number: 2 };
        assert_eq!(field.to_swift_string(), ":16A:2");
    }
}
