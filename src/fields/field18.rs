use super::swift_utils::parse_swift_digits;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 18A: Number of Repetitions**
///
/// Specifies the number of times fields 30F (Payment Date) and 32H
/// (Currency, Payment Amount) appear in MT 320 sequence I (Additional Amounts).
///
/// **Format:** `5n` (Number)
/// **Constraints:** Must equal the number of occurrences of field 30F in
/// sequence I (D96) - validated at message level.
///
/// **Example:**
/// ```text
/// :18A:2
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field18A {
    /// Number of repetitions (1 to 5 digits)
    pub number: u32,
}

impl SwiftField for Field18A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() || input.len() > 5 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 18A number must be 1 to 5 digits, found {}",
                    input.len()
                ),
            });
        }
        let digits = parse_swift_digits(input, "Field 18A number")?;
        let number: u32 = digits.parse().map_err(|_| ParseError::InvalidFormat {
            message: "Field 18A number must be numeric".to_string(),
        })?;
        Ok(Field18A { number })
    }

    fn to_swift_string(&self) -> String {
        format!(":18A:{}", self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field18a_parse() {
        let field = Field18A::parse("1").unwrap();
        assert_eq!(field.number, 1);

        let field = Field18A::parse("2").unwrap();
        assert_eq!(field.number, 2);

        let field = Field18A::parse("99999").unwrap();
        assert_eq!(field.number, 99999);

        // 6 digits is too long
        assert!(Field18A::parse("123456").is_err());

        // Non-numeric or empty
        assert!(Field18A::parse("ABC").is_err());
        assert!(Field18A::parse("").is_err());
    }

    #[test]
    fn test_field18a_to_swift_string() {
        let field = Field18A { number: 2 };
        assert_eq!(field.to_swift_string(), ":18A:2");
    }
}
