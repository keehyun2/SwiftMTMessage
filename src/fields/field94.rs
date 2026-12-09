use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 94A: Scope of Operation**
///
/// Specifies the role of the Sender and the Receiver in the execution of the
/// confirmed trade. Absence means the Sender and Receiver are principals
/// (BILA).
///
/// **Format:** `4!c` (Scope)
/// **Codes (T36):** AGNT, BILA, BROK
///
/// **Example:**
/// ```text
/// :94A:BROK
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field94A {
    /// Scope of operation code
    pub scope: String,
}

impl SwiftField for Field94A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 3] = ["AGNT", "BILA", "BROK"];
        if !CODES.contains(&input) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 94A must be one of AGNT, BILA, BROK, found '{}'",
                    input
                ),
            });
        }
        Ok(Field94A {
            scope: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":94A:{}", self.scope)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field94a_parse() {
        for code in ["AGNT", "BILA", "BROK"] {
            assert!(Field94A::parse(code).is_ok());
        }
        assert!(Field94A::parse("ANDF").is_err());
        assert!(Field94A::parse("XXXX").is_err());
    }

    #[test]
    fn test_field94a_to_swift_string() {
        let field = Field94A {
            scope: "BROK".to_string(),
        };
        assert_eq!(field.to_swift_string(), ":94A:BROK");
    }
}
