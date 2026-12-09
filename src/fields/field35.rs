use super::swift_utils::parse_swift_chars;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 35B: Identification of Financial Instrument**
///
/// The ISIN or other identifier for the instrument that was traded, with an
/// optional description.
///
/// **Format:** `[ISIN1!e12!c]<crlf>[4*35x]` (Identification of Instrument)
/// (Description of Instrument)
/// **Constraints:** T12 (identification must start with code ISIN), T17 (at
/// least identification or description must be present).
///
/// **Example:**
/// ```text
/// :35B:ISIN US0003500A49
/// ACME CORP SHARES
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field35B {
    /// ISIN code (12 characters after the "ISIN" prefix)
    pub isin: Option<String>,
    /// Description lines (up to 4 lines, 35 chars each)
    pub description: Vec<String>,
}

impl SwiftField for Field35B {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let mut isin = None;
        let lines: Vec<&str> = input.lines().collect();
        let mut desc_start = 0;

        // Optional first line: ISIN1!e12!c (mandatory single space after ISIN)
        if let Some(&first) = lines.first()
            && let Some(after_isin) = first.strip_prefix("ISIN")
        {
            let Some(code) = after_isin.strip_prefix(' ') else {
                return Err(ParseError::InvalidFormat {
                    message: "Field 35B ISIN must be followed by a single space (ISIN1!e12!c)"
                        .to_string(),
                });
            };
            if code.len() != 12
                || !code
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                return Err(ParseError::InvalidFormat {
                    message: format!(
                        "Field 35B ISIN code must be 12!c (12 uppercase alphanumeric chars), found '{}'",
                        code
                    ),
                });
            }
            isin = Some(code.to_string());
            desc_start = 1;
        }

        // Description: up to 4 lines of 35x
        let mut description = Vec::new();
        for &line in lines.get(desc_start..).unwrap_or(&[]) {
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 35B description lines must not exceed 35 characters"
                        .to_string(),
                });
            }
            parse_swift_chars(line, "Field 35B description")?;
            description.push(line.to_string());
        }
        if description.len() > 4 {
            return Err(ParseError::InvalidFormat {
                message: "Field 35B description allows a maximum of 4 lines".to_string(),
            });
        }

        // T17: at least identification or description must be present
        if isin.is_none() && description.is_empty() {
            return Err(ParseError::InvalidFormat {
                message:
                    "Field 35B requires identification (ISIN) or description of instrument (T17)"
                        .to_string(),
            });
        }

        Ok(Field35B { isin, description })
    }

    fn to_swift_string(&self) -> String {
        let mut result = String::new();
        if let Some(ref code) = self.isin {
            result.push_str("ISIN ");
            result.push_str(code);
        }
        for (i, line) in self.description.iter().enumerate() {
            if i > 0 || !result.is_empty() {
                result.push('\n');
            }
            result.push_str(line);
        }
        format!(":35B:{}", result)
    }
}

/// **Field 35C: Digital Token Identifier**
///
/// Specifies the digital token identifier (DTI) for a non-deliverable trade
/// between an ISO 4217 currency and a digital token. May be an ISO 24165
/// identifier, optionally with a description. Only allowed per rule C9.
///
/// **Format:** `9x[/30x]` (Digital Token Identifier)(Description)
///
/// **Example:**
/// ```text
/// :35C:BTCEUR28X
/// BITCOIN/EURO PAIR
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field35C {
    /// Digital token identifier (9 chars)
    pub token_identifier: String,
    /// Optional description (max 30 chars)
    pub description: Option<String>,
}

impl SwiftField for Field35C {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Format: 9x[/30x]
        let (token_identifier, description) = match input.split_once('/') {
            Some((id, desc)) => {
                if id.is_empty() || id.len() > 9 {
                    return Err(ParseError::InvalidFormat {
                        message: format!(
                            "Field 35C identifier must be 1..=9 characters (9x), found {}",
                            id.len()
                        ),
                    });
                }
                if desc.is_empty() || desc.len() > 30 {
                    return Err(ParseError::InvalidFormat {
                        message: format!(
                            "Field 35C description must be 1..=30 characters (30x), found {}",
                            desc.len()
                        ),
                    });
                }
                parse_swift_chars(id, "Field 35C identifier")?;
                parse_swift_chars(desc, "Field 35C description")?;
                (id, Some(desc.to_string()))
            }
            None => {
                if input.is_empty() || input.len() > 9 {
                    return Err(ParseError::InvalidFormat {
                        message: format!(
                            "Field 35C identifier must be 1..=9 characters (9x), found {}",
                            input.len()
                        ),
                    });
                }
                parse_swift_chars(input, "Field 35C identifier")?;
                (input, None)
            }
        };

        Ok(Field35C {
            token_identifier: token_identifier.to_string(),
            description,
        })
    }

    fn to_swift_string(&self) -> String {
        match &self.description {
            Some(desc) => format!(":35C:{}/{}", self.token_identifier, desc),
            None => format!(":35C:{}", self.token_identifier),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field35b_parse_isin() {
        let field = Field35B::parse("ISIN US0003500A49").unwrap();
        assert_eq!(field.isin.as_deref(), Some("US0003500A49"));
        assert!(field.description.is_empty());

        let field = Field35B::parse("ISIN US0003500A49\nACME CORP SHARES").unwrap();
        assert_eq!(field.isin.as_deref(), Some("US0003500A49"));
        assert_eq!(field.description, vec!["ACME CORP SHARES"]);
        assert_eq!(
            field.to_swift_string(),
            ":35B:ISIN US0003500A49\nACME CORP SHARES"
        );
    }

    #[test]
    fn test_field35b_description_only() {
        // T17: description alone is allowed
        let field = Field35B::parse("BILATERAL CODE /ABC123/").unwrap();
        assert!(field.isin.is_none());
        assert_eq!(field.description, vec!["BILATERAL CODE /ABC123/"]);
    }

    #[test]
    fn test_field35b_invalid() {
        // Empty (T17)
        assert!(Field35B::parse("").is_err());

        // Wrong ISIN length or missing space or non-alphanumeric (T12)
        assert!(Field35B::parse("ISIN US0003500A4").is_err());
        assert!(Field35B::parse("ISIN US0003500A499").is_err());
        assert!(Field35B::parse("ISINUS0003500A49").is_err());
        assert!(Field35B::parse("ISIN us0003500a49").is_err());

        // More than 4 description lines
        assert!(Field35B::parse("A\nB\nC\nD\nE").is_err());

        // Description line too long
        assert!(Field35B::parse(&"A".repeat(36)).is_err());
    }

    #[test]
    fn test_field35c_parse() {
        let field = Field35C::parse("BTCEUR28X").unwrap();
        assert_eq!(field.token_identifier, "BTCEUR28X");
        assert!(field.description.is_none());
        assert_eq!(field.to_swift_string(), ":35C:BTCEUR28X");

        let field = Field35C::parse("BTCEUR28X/Bitcoin Euro").unwrap();
        assert_eq!(field.description.as_deref(), Some("Bitcoin Euro"));
        assert_eq!(field.to_swift_string(), ":35C:BTCEUR28X/Bitcoin Euro");

        // 9x allows up to 9 chars; empty, >9 chars, or empty description after '/' fail
        assert!(Field35C::parse("BTC123").is_ok());
        assert!(Field35C::parse("").is_err());
        assert!(Field35C::parse("1234567890").is_err());
        assert!(Field35C::parse("BTCEUR28X/").is_err());
        assert!(Field35C::parse("BTCEUR28X/description longer than thirty chars!").is_err());
    }
}
