use super::swift_utils::{parse_max_length, parse_swift_chars};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 21 NoOption: Transaction Reference**
///
/// Basic transaction reference for customer payment instructions.
///
/// **Format:** `16x` (max 16 chars)
/// **Constraints:** No leading/trailing slashes, no consecutive slashes
///
/// **Example:**
/// ```text
/// :21:REF20240719001
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21NoOption {
    /// Transaction reference (max 16 chars, no slashes at start/end or consecutive)
    pub reference: String,
}

impl SwiftField for Field21NoOption {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Parse the reference with max length of 16
        let reference = parse_max_length(input, 16, "Field 21 reference")?;

        // Validate SWIFT character set
        parse_swift_chars(&reference, "Field 21 reference")?;

        // Additional validation: no leading/trailing slashes
        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21 reference cannot start or end with '/'".to_string(),
            });
        }

        // Additional validation: no consecutive slashes
        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21 reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21NoOption { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21:{}", self.reference)
    }
}

/// **Field 21C: Customer-Specific Reference**
///
/// Extended reference for customer-specific transactions and treasury operations.
///
/// **Format:** `35x` (max 35 chars)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21C {
    /// Customer reference (max 35 chars)
    pub reference: String,
}

impl SwiftField for Field21C {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 35, "Field 21C reference")?;
        parse_swift_chars(&reference, "Field 21C reference")?;

        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21C reference cannot start or end with '/'".to_string(),
            });
        }

        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21C reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21C { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21C:{}", self.reference)
    }
}

/// **Field 21D: Deal Reference**
///
/// Deal reference for treasury and money market transactions.
///
/// **Format:** `35x` (max 35 chars)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21D {
    /// Deal reference (max 35 chars)
    pub reference: String,
}

impl SwiftField for Field21D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 35, "Field 21D reference")?;
        parse_swift_chars(&reference, "Field 21D reference")?;

        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21D reference cannot start or end with '/'".to_string(),
            });
        }

        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21D reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21D { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21D:{}", self.reference)
    }
}

/// **Field 21E: Related Reference**
///
/// Reference to related transaction or instruction for linking operations.
///
/// **Format:** `35x` (max 35 chars)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21E {
    /// Related reference (max 35 chars)
    pub reference: String,
}

impl SwiftField for Field21E {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 35, "Field 21E reference")?;
        parse_swift_chars(&reference, "Field 21E reference")?;

        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21E reference cannot start or end with '/'".to_string(),
            });
        }

        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21E reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21E { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21E:{}", self.reference)
    }
}

/// **Field 21F: File Reference**
///
/// File reference for batch payment operations and MT102 messages.
///
/// **Format:** `16x` (max 16 chars)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21F {
    /// File reference (max 16 chars)
    pub reference: String,
}

impl SwiftField for Field21F {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 16, "Field 21F reference")?;
        parse_swift_chars(&reference, "Field 21F reference")?;

        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21F reference cannot start or end with '/'".to_string(),
            });
        }

        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21F reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21F { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21F:{}", self.reference)
    }
}

/// **Field 21R: Related File Reference**
///
/// Reference to related file for linking batch operations.
///
/// **Format:** `16x` (max 16 chars)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21R {
    /// Related file reference (max 16 chars)
    pub reference: String,
}

impl SwiftField for Field21R {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 16, "Field 21R reference")?;
        parse_swift_chars(&reference, "Field 21R reference")?;

        if reference.starts_with('/') || reference.ends_with('/') {
            return Err(ParseError::InvalidFormat {
                message: "Field 21R reference cannot start or end with '/'".to_string(),
            });
        }

        if reference.contains("//") {
            return Err(ParseError::InvalidFormat {
                message: "Field 21R reference cannot contain consecutive slashes '//'".to_string(),
            });
        }

        Ok(Field21R { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21R:{}", self.reference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field21_no_option() {
        let field = Field21NoOption::parse("REF20240719001").unwrap();
        assert_eq!(field.reference, "REF20240719001");
        assert_eq!(field.to_swift_string(), ":21:REF20240719001");

        // Test max length
        assert!(Field21NoOption::parse("1234567890ABCDEF").is_ok());
        assert!(Field21NoOption::parse("1234567890ABCDEFG").is_err());

        // Test slash validation
        assert!(Field21NoOption::parse("/REF123").is_err());
        assert!(Field21NoOption::parse("REF123/").is_err());
        assert!(Field21NoOption::parse("REF//123").is_err());
    }

    #[test]
    fn test_field21c() {
        let field = Field21C::parse("TREASURY/SWAP/2024/07/19/001").unwrap();
        assert_eq!(field.reference, "TREASURY/SWAP/2024/07/19/001");

        // Test max length (35 chars)
        let long_ref = "12345678901234567890123456789012345";
        assert!(Field21C::parse(long_ref).is_ok());
        assert!(Field21C::parse(&format!("{}X", long_ref)).is_err());
    }

    #[test]
    fn test_field21d() {
        let field = Field21D::parse("FX-DEAL-20240719-EUR-USD").unwrap();
        assert_eq!(field.reference, "FX-DEAL-20240719-EUR-USD");
        assert_eq!(field.to_swift_string(), ":21D:FX-DEAL-20240719-EUR-USD");
    }

    #[test]
    fn test_field21e() {
        let field = Field21E::parse("ORIGINAL-REF-123456").unwrap();
        assert_eq!(field.reference, "ORIGINAL-REF-123456");
    }

    #[test]
    fn test_field21f() {
        let field = Field21F::parse("BATCH-20240719").unwrap();
        assert_eq!(field.reference, "BATCH-20240719");

        // Test 16 char limit
        assert!(Field21F::parse("1234567890ABCDEF").is_ok());
        assert!(Field21F::parse("1234567890ABCDEFG").is_err());
    }

    #[test]
    fn test_field21r() {
        let field = Field21R::parse("FILE-REF-001").unwrap();
        assert_eq!(field.reference, "FILE-REF-001");
        assert_eq!(field.to_swift_string(), ":21R:FILE-REF-001");
    }
}

/// **Field 21A: Reference to Opening Confirmation**
///
/// Identification of the non-deliverable or cash-settled opening confirmation
/// message to which the current valuation message is related (MT300, rule C8).
///
/// **Format:** `16x`
/// **Constraints:** T26 slash rules.
///
/// **Example:**
/// ```text
/// :21A:456
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21A {
    /// Reference (max 16 chars, T26 slash rules)
    pub reference: String,
}

impl SwiftField for Field21A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 21A reference cannot be empty".to_string(),
            });
        }
        let reference = parse_max_length(input, 16, "Field 21A reference")?;
        parse_swift_chars(&reference, "Field 21A reference")?;
        validate_no_double_slash(&reference, "Field 21A reference")?;
        Ok(Field21A { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21A:{}", self.reference)
    }
}

/// **Field 21G: Broker's Reference**
///
/// The broker's reference for the deal (MT300 sequence C).
///
/// **Format:** `16x`
/// **Constraints:** T26 slash rules.
///
/// **Example:**
/// ```text
/// :21G:BRKREF123
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21G {
    /// Broker's reference (max 16 chars, T26 slash rules)
    pub reference: String,
}

impl SwiftField for Field21G {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 21G reference cannot be empty".to_string(),
            });
        }
        let reference = parse_max_length(input, 16, "Field 21G reference")?;
        parse_swift_chars(&reference, "Field 21G reference")?;
        validate_no_double_slash(&reference, "Field 21G reference")?;
        Ok(Field21G { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":21G:{}", self.reference)
    }
}

/// Event type codes for Field 21H (T36).
pub const FIELD21H_EVENT_CODES: &[&str] = &[
    "EAMT", // Early delivery
    "PEAM", // Partial early delivery
    "PRUR", // Partial unwind rollover
    "PRUW", // Partial unwind
    "ROLL", // Rollover
    "UNWD", // Unwind
    "UNWR", // Unwind rollover
];

/// **Field 21H: Event Type and Reference**
///
/// The type of post-trade event being confirmed and a reference to the
/// original trade to which it relates (MT300 sequence F).
///
/// **Format:** `4!c/16x` (Event Type)(Reference of Previous Confirmation)
/// **Codes (T36):** EAMT, PEAM, PRUR, PRUW, ROLL, UNWD, UNWR
/// **Constraints:** reference must obey T26 slash rules.
///
/// **Example:**
/// ```text
/// :21H:ROLL/789
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21H {
    /// Event type code (4!c)
    pub event_type: String,
    /// Reference of previous confirmation (max 16 chars, T26)
    pub reference: String,
}

impl SwiftField for Field21H {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let (event_type, reference) =
            input
                .split_once('/')
                .ok_or_else(|| ParseError::InvalidFormat {
                    message: "Field 21H must be 4!c/16x (Event Type/Reference)".to_string(),
                })?;

        if !FIELD21H_EVENT_CODES.contains(&event_type) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 21H event type must be one of {}, found '{}'",
                    FIELD21H_EVENT_CODES.join(", "),
                    event_type
                ),
            });
        }

        if reference.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 21H reference cannot be empty".to_string(),
            });
        }
        let reference = parse_max_length(reference, 16, "Field 21H reference")?;
        parse_swift_chars(&reference, "Field 21H reference")?;
        validate_no_double_slash(&reference, "Field 21H reference")?;

        Ok(Field21H {
            event_type: event_type.to_string(),
            reference,
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":21H:{}/{}", self.event_type, self.reference)
    }
}

/// **Field 21N: Contract Number Party A**
///
/// Specifies the contract number of the transaction from party A's viewpoint
/// (MT320 sequence A, rule C2).
///
/// **Format:** `16x` (Contract Number)
///
/// **Example:**
/// ```text
/// :21N:LN1234567890
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field21N {
    /// Contract number assigned by party A (max 16 chars)
    pub contract_number: String,
}

impl SwiftField for Field21N {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 21N contract number cannot be empty".to_string(),
            });
        }
        let contract_number = parse_max_length(input, 16, "Field 21N contract number")?;
        parse_swift_chars(&contract_number, "Field 21N contract number")?;
        Ok(Field21N { contract_number })
    }

    fn to_swift_string(&self) -> String {
        format!(":21N:{}", self.contract_number)
    }
}

/// Validate T26 slash rules: no leading/trailing slash, no '//'.
fn validate_no_double_slash(value: &str, field_name: &str) -> Result<(), ParseError> {
    if value.starts_with('/') || value.ends_with('/') {
        return Err(ParseError::InvalidFormat {
            message: format!("{} cannot start or end with '/'", field_name),
        });
    }
    if value.contains("//") {
        return Err(ParseError::InvalidFormat {
            message: format!("{} cannot contain consecutive slashes '//'", field_name),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests_21_mt300 {
    use super::*;

    #[test]
    fn test_field21a_parse() {
        let field = Field21A::parse("456").unwrap();
        assert_eq!(field.reference, "456");
        assert_eq!(field.to_swift_string(), ":21A:456");

        // T26 rules
        assert!(Field21A::parse("/REF").is_err());
        assert!(Field21A::parse("REF/").is_err());
        assert!(Field21A::parse("RE//F").is_err());
        assert!(Field21A::parse(&"A".repeat(17)).is_err());
    }

    #[test]
    fn test_field21f_g_parse() {
        assert!(Field21F::parse("LIABILITY1").is_ok());
        assert!(Field21F::parse("LI//ABILITY").is_err());
        assert!(Field21G::parse("BRKREF123").is_ok());
        assert_eq!(
            Field21G::parse("BRKREF123").unwrap().to_swift_string(),
            ":21G:BRKREF123"
        );
    }

    #[test]
    fn test_field21h_parse() {
        let field = Field21H::parse("ROLL/789").unwrap();
        assert_eq!(field.event_type, "ROLL");
        assert_eq!(field.reference, "789");
        assert_eq!(field.to_swift_string(), ":21H:ROLL/789");

        for code in FIELD21H_EVENT_CODES {
            assert!(Field21H::parse(&format!("{}/REF", code)).is_ok());
        }
        assert!(Field21H::parse("XXXX/REF").is_err());
        assert!(Field21H::parse("ROLL").is_err());
        assert!(Field21H::parse("ROLL//REF").is_err());
    }

    #[test]
    fn test_field21n_parse() {
        let field = Field21N::parse("LN1234567890").unwrap();
        assert_eq!(field.contract_number, "LN1234567890");
        assert_eq!(field.to_swift_string(), ":21N:LN1234567890");

        assert!(Field21N::parse("").is_err());
        assert!(Field21N::parse(&"A".repeat(17)).is_err());
    }
}
