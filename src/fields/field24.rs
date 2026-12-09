use super::swift_utils::{parse_max_length, parse_swift_chars};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 24D: Dealing Method**
///
/// Specifies how the deal was agreed.
///
/// **Format:** `4!c[/35x]` (Method)(Additional Information)
/// **Codes (T68):** BROK, ELEC, FAXT, PHON, TELX
///
/// **Example:**
/// ```text
/// :24D:ELEC/EBS
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field24D {
    /// Dealing method code
    pub method: String,
    /// Optional additional information (max 35 chars)
    pub additional_information: Option<String>,
}

impl SwiftField for Field24D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 5] = ["BROK", "ELEC", "FAXT", "PHON", "TELX"];

        let (method, additional) = match input.split_once('/') {
            Some((m, info)) => (m, Some(info)),
            None => (input, None),
        };

        if !CODES.contains(&method) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 24D method must be one of BROK, ELEC, FAXT, PHON, TELX, found '{}'",
                    method
                ),
            });
        }

        let additional_information = match additional {
            Some(info) => {
                if info.is_empty() {
                    return Err(ParseError::InvalidFormat {
                        message: "Field 24D additional information after '/' cannot be empty"
                            .to_string(),
                    });
                }
                let info = parse_max_length(info, 35, "Field 24D additional information")?;
                parse_swift_chars(&info, "Field 24D additional information")?;
                Some(info)
            }
            None => None,
        };

        Ok(Field24D {
            method: method.to_string(),
            additional_information,
        })
    }

    fn to_swift_string(&self) -> String {
        match &self.additional_information {
            Some(info) => format!(":24D:{}/{}", self.method, info),
            None => format!(":24D:{}", self.method),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field24d_parse() {
        let field = Field24D::parse("BROK").unwrap();
        assert_eq!(field.method, "BROK");
        assert!(field.additional_information.is_none());

        let field = Field24D::parse("ELEC/EBS").unwrap();
        assert_eq!(field.method, "ELEC");
        assert_eq!(field.additional_information.as_deref(), Some("EBS"));

        assert!(Field24D::parse("VOICE").is_err());
        assert!(Field24D::parse(&"A".repeat(36)).is_err());
    }

    #[test]
    fn test_field24d_to_swift_string() {
        let field = Field24D::parse("BROK").unwrap();
        assert_eq!(field.to_swift_string(), ":24D:BROK");

        let field = Field24D::parse("ELEC/EBS").unwrap();
        assert_eq!(field.to_swift_string(), ":24D:ELEC/EBS");
    }
}
