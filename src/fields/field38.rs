use super::swift_utils::{parse_exact_length, parse_swift_digits};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 38J: Number of Days**
///
/// Specifies the number of days or months between interest payments starting
/// from the date specified in field 30F (MT320 sequence B).
///
/// **Format:** `1!a3!n` (Indicator)(Number)
/// **Codes:** Indicator must be `D` (Days) or `M` (Months) (T61).
///
/// **Example:**
/// ```text
/// :38J:D030
/// :38J:M003
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field38J {
    /// Period indicator: 'D' (Days) or 'M' (Months)
    pub indicator: char,
    /// Number of days or months (3!n)
    pub number: u16,
}

impl SwiftField for Field38J {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let value = parse_exact_length(input, 4, "Field 38J")?;
        let indicator = value.chars().next().unwrap();
        if indicator != 'D' && indicator != 'M' {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 38J indicator must be 'D' or 'M' (T61), found '{}'",
                    indicator
                ),
            });
        }

        let digits = parse_swift_digits(&value[1..4], "Field 38J number")?;
        let number: u16 = digits.parse().map_err(|_| ParseError::InvalidFormat {
            message: "Field 38J number must be 3 digits".to_string(),
        })?;

        Ok(Field38J { indicator, number })
    }

    fn to_swift_string(&self) -> String {
        format!(":38J:{}{:03}", self.indicator, self.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field38j_parse_valid() {
        let field = Field38J::parse("D030").unwrap();
        assert_eq!(field.indicator, 'D');
        assert_eq!(field.number, 30);
        assert_eq!(field.to_swift_string(), ":38J:D030");

        let field = Field38J::parse("M003").unwrap();
        assert_eq!(field.indicator, 'M');
        assert_eq!(field.number, 3);
        assert_eq!(field.to_swift_string(), ":38J:M003");

        let field = Field38J::parse("D001").unwrap();
        assert_eq!(field.to_swift_string(), ":38J:D001");

        let field = Field38J::parse("M012").unwrap();
        assert_eq!(field.to_swift_string(), ":38J:M012");
    }

    #[test]
    fn test_field38j_parse_invalid() {
        assert!(Field38J::parse("Y003").is_err());
        assert!(Field38J::parse("D30").is_err());
        assert!(Field38J::parse("D0030").is_err());
        assert!(Field38J::parse("D12A").is_err());
        assert!(Field38J::parse("").is_err());
    }
}
