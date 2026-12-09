use super::swift_utils::{
    parse_alphanumeric, parse_exact_length, parse_max_length, parse_swift_chars,
};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 26T: Transaction Type Code**
///
/// Specifies transaction type using standardized 3-character codes for categorization and processing.
///
/// **Format:** `3!c` (exactly 3 alphanumeric chars)
/// **Common Codes:** PAY, SAL, FXD, DIV, TRD, INT
///
/// **Example:**
/// ```text
/// :26T:PAY
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field26T {
    /// Transaction type code (3 chars, alphanumeric)
    pub type_code: String,
}

impl SwiftField for Field26T {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Must be exactly 3 characters
        let type_code = parse_exact_length(input, 3, "Field 26T type code")?;

        // Must be alphanumeric
        parse_alphanumeric(&type_code, "Field 26T type code")?;

        Ok(Field26T { type_code })
    }

    fn to_swift_string(&self) -> String {
        format!(":26T:{}", self.type_code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field26t_valid() {
        let field = Field26T::parse("PAY").unwrap();
        assert_eq!(field.type_code, "PAY");
        assert_eq!(field.to_swift_string(), ":26T:PAY");

        let field = Field26T::parse("FXD").unwrap();
        assert_eq!(field.type_code, "FXD");

        let field = Field26T::parse("123").unwrap();
        assert_eq!(field.type_code, "123");

        let field = Field26T::parse("A1B").unwrap();
        assert_eq!(field.type_code, "A1B");
    }

    #[test]
    fn test_field26t_invalid() {
        // Too short
        assert!(Field26T::parse("PA").is_err());

        // Too long
        assert!(Field26T::parse("PAYM").is_err());

        // Non-alphanumeric characters
        assert!(Field26T::parse("PA-").is_err());
        assert!(Field26T::parse("P@Y").is_err());
    }
}

/// **Field 26H: Counterparty's Reference**
///
/// The counterparty's reference for the deal (MT300 sequence C).
///
/// **Format:** `16x`
/// **Constraints:** T26 slash rules.
///
/// **Example:**
/// ```text
/// :26H:CPTYREF123
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field26H {
    /// Counterparty's reference (max 16 chars, T26 slash rules)
    pub reference: String,
}

impl SwiftField for Field26H {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 26H reference cannot be empty".to_string(),
            });
        }
        let reference = parse_max_length(input, 16, "Field 26H reference")?;
        parse_swift_chars(&reference, "Field 26H reference")?;
        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 26H reference cannot start or end with '/'".to_string(),
            });
        }
        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 26H reference cannot contain consecutive slashes '//'".to_string(),
            });
        }
        Ok(Field26H { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":26H:{}", self.reference)
    }
}

/// **Field 26K: Calculation Agent**
///
/// The party that will act as calculation agent for a cash-settled trade
/// (MT300 sequence A, rule C8).
///
/// **Format:** `4!c` (Calculation Agent)
/// **Codes (T36):** ISDA, JOIN, PTYA, PTYB
///
/// **Example:**
/// ```text
/// :26K:ISDA
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field26K {
    /// Calculation agent code
    pub calculation_agent: String,
}

impl SwiftField for Field26K {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 4] = ["ISDA", "JOIN", "PTYA", "PTYB"];
        if !CODES.contains(&input) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 26K must be one of ISDA, JOIN, PTYA, PTYB, found '{}'",
                    input
                ),
            });
        }
        Ok(Field26K {
            calculation_agent: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":26K:{}", self.calculation_agent)
    }
}

#[cfg(test)]
mod tests_26_mt300 {
    use super::*;

    #[test]
    fn test_field26h_parse() {
        let field = Field26H::parse("CPTYREF123").unwrap();
        assert_eq!(field.reference, "CPTYREF123");
        assert_eq!(field.to_swift_string(), ":26H:CPTYREF123");

        assert!(Field26H::parse("/REF").is_err());
        assert!(Field26H::parse("REF//X").is_err());
        assert!(Field26H::parse(&"A".repeat(17)).is_err());
    }

    #[test]
    fn test_field26k_parse() {
        for code in ["ISDA", "JOIN", "PTYA", "PTYB"] {
            assert!(Field26K::parse(code).is_ok());
        }
        assert!(Field26K::parse("JOINT").is_err());
        assert_eq!(
            Field26K::parse("PTYA").unwrap().to_swift_string(),
            ":26K:PTYA"
        );
    }
}
