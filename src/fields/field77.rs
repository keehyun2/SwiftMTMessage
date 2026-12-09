use super::field_utils::validate_multiline_text;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 77T: Envelope Contents**
///
/// Structured envelope information for regulatory and compliance documentation.
///
/// **Format:** `9000z` (max 9000 characters, any character including spaces/newlines)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field77T {
    /// Envelope content (max 9000 characters)
    pub envelope_content: String,
}

impl SwiftField for Field77T {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 77T cannot be empty".to_string(),
            });
        }

        if input.len() > 9000 {
            return Err(ParseError::InvalidFormat {
                message: format!("Field 77T exceeds 9000 characters, found {}", input.len()),
            });
        }

        // Note: 'z' format allows any character including spaces and newlines
        // No character set validation needed for this format

        Ok(Field77T {
            envelope_content: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":77T:{}", self.envelope_content)
    }
}

/// **Field 77A: Extended Narrative**
///
/// Extended narrative information for detailed documentation.
///
/// **Format:** `20*35x` (max 20 lines, 35 chars each)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field77A {
    /// Extended narrative content (max 20 lines, 35 chars each)
    pub narrative: Vec<String>,
}

impl SwiftField for Field77A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        let narrative = validate_multiline_text(&lines, 20, 35, "Field 77A")?;
        Ok(Field77A { narrative })
    }

    fn to_swift_string(&self) -> String {
        format!(":77A:{}", self.narrative.join("\n"))
    }
}

/// **Field 77B: Short Narrative**
///
/// Short narrative information for concise documentation.
///
/// **Format:** `3*35x` (max 3 lines, 35 chars each)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field77B {
    /// Short narrative content (max 3 lines, 35 chars each)
    pub narrative: Vec<String>,
}

impl SwiftField for Field77B {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        let narrative = validate_multiline_text(&lines, 3, 35, "Field 77B")?;
        Ok(Field77B { narrative })
    }

    fn to_swift_string(&self) -> String {
        format!(":77B:{}", self.narrative.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field77t_valid() {
        let content = "This is envelope content with multiple lines\nAnd special characters\nRegulatory information";
        let field = Field77T::parse(content).unwrap();
        assert_eq!(field.envelope_content, content);
        assert_eq!(field.to_swift_string(), format!(":77T:{}", content));

        // Large content
        let large_content = "x".repeat(9000);
        let field = Field77T::parse(&large_content).unwrap();
        assert_eq!(field.envelope_content.len(), 9000);
    }

    #[test]
    fn test_field77t_invalid() {
        // Empty
        assert!(Field77T::parse("").is_err());

        // Too large
        let content = "x".repeat(9001);
        assert!(Field77T::parse(&content).is_err());
    }

    #[test]
    fn test_field77a_valid() {
        let field = Field77A::parse("LINE 1\nLINE 2\nLINE 3").unwrap();
        assert_eq!(field.narrative.len(), 3);
        assert_eq!(field.narrative[0], "LINE 1");
        assert_eq!(field.narrative[1], "LINE 2");
        assert_eq!(field.narrative[2], "LINE 3");

        // Single line
        let field = Field77A::parse("SINGLE LINE").unwrap();
        assert_eq!(field.narrative.len(), 1);

        // Max lines
        let mut lines = Vec::new();
        for i in 1..=20 {
            lines.push(format!("LINE {}", i));
        }
        let field = Field77A::parse(&lines.join("\n")).unwrap();
        assert_eq!(field.narrative.len(), 20);
    }

    #[test]
    fn test_field77a_invalid() {
        // Empty
        assert!(Field77A::parse("").is_err());

        // Too many lines
        let mut lines = Vec::new();
        for i in 1..=21 {
            lines.push(format!("LINE {}", i));
        }
        assert!(Field77A::parse(&lines.join("\n")).is_err());

        // Line too long
        assert!(
            Field77A::parse("THIS LINE IS TOO LONG AND EXCEEDS THE 35 CHARACTER LIMIT").is_err()
        );
    }

    #[test]
    fn test_field77b_valid() {
        let field = Field77B::parse("LINE 1\nLINE 2\nLINE 3").unwrap();
        assert_eq!(field.narrative.len(), 3);
        assert_eq!(field.narrative[0], "LINE 1");
        assert_eq!(field.narrative[1], "LINE 2");
        assert_eq!(field.narrative[2], "LINE 3");

        // Single line
        let field = Field77B::parse("SINGLE LINE").unwrap();
        assert_eq!(field.narrative.len(), 1);
    }

    #[test]
    fn test_field77b_invalid() {
        // Empty
        assert!(Field77B::parse("").is_err());

        // Too many lines
        assert!(Field77B::parse("L1\nL2\nL3\nL4").is_err());

        // Line too long
        assert!(
            Field77B::parse("THIS LINE IS TOO LONG AND EXCEEDS THE 35 CHARACTER LIMIT").is_err()
        );
    }
}

/// Agreement type codes for Field 77H (T47).
pub const FIELD77H_AGREEMENT_CODES: &[&str] = &[
    "AFB",    // AFB Master Agreement
    "DERV",   // Deutscher Rahmenvertrag für Finanztermingeschäfte
    "FBF",    // Fédération Bancaire Française Master Agreement
    "FEOMA",  // FEOMA Master Agreement
    "ICOM",   // ICOM Master Agreement
    "IFEMA",  // IFEMA Master Agreement
    "ISDA",   // ISDA Master Agreement
    "ISDACN", // ISDA Master Agreement plus Additional Disruption Event Provisions for an Offshore Deliverable CNY Transaction
    "ISDACS", // ISDA Master Agreement Plus Additional Provisions for Cash-Settled Forwards and Options (CSF, CSO) in Deliverable Currencies
    "OTHER",  // Another type of bilateral agreement (specified in field 77D)
];

// Serde helper for Option<NaiveDate> in YYYYMMDD format
mod option_date_string {
    use chrono::NaiveDate;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        date: &Option<NaiveDate>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match date {
            Some(d) => serializer.serialize_str(&d.format("%Y%m%d").to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NaiveDate>, D::Error> {
        let s: Option<String> = Option::deserialize(deserializer)?;
        match s {
            Some(s) => NaiveDate::parse_from_str(&s, "%Y%m%d")
                .map(Some)
                .map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}

/// **Field 77H: Type, Date, Version of the Agreement**
///
/// Specifies the type of the agreement covering the transaction, optionally
/// followed by the date the agreement was signed and the version year
/// (MT300 sequence A).
///
/// **Format:** `6a[/8!n][//4!n]` (Type of Agreement)(Date)(Version)
/// **Codes (T47):** AFB, DERV, FBF, FEOMA, ICOM, IFEMA, ISDA, ISDACN,
/// ISDACS, OTHER
/// **Constraints:** T50 (date YYYYMMDD, version YYYY).
///
/// **Example:**
/// ```text
/// :77H:ISDA
/// :77H:ISDA/20150701//2018
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field77H {
    /// Type of agreement code (6a, T47)
    pub agreement_type: String,
    /// Optional agreement date (8!n YYYYMMDD)
    #[serde(
        default,
        with = "option_date_string",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "jsonschema", schemars(with = "Option<String>"))]
    pub date: Option<chrono::NaiveDate>,
    /// Optional version year (4!n YYYY)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

impl SwiftField for Field77H {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Type of agreement: up to 6 alphanumeric characters (T47)
        let code_len = input
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .count();
        if code_len == 0 || code_len > 6 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 77H type of agreement must be 1-6 alphanumeric characters, found {}",
                    code_len
                ),
            });
        }
        let agreement_type = &input[0..code_len];
        if !agreement_type
            .chars()
            .all(|c| c.is_ascii_alphanumeric() && c.is_ascii_uppercase())
        {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 77H type of agreement must be 6 uppercase alphanumeric characters (T47), found '{}'",
                    agreement_type
                ),
            });
        }
        if !FIELD77H_AGREEMENT_CODES.contains(&agreement_type) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 77H agreement type must be one of {}, found '{}'",
                    FIELD77H_AGREEMENT_CODES.join(", "),
                    agreement_type
                ),
            });
        }

        let mut date = None;
        let mut version = None;

        let rest = &input[code_len..];
        if !rest.is_empty() {
            // [/8!n] date, then optional [//4!n] version
            let date_part = rest
                .strip_prefix('/')
                .ok_or_else(|| ParseError::InvalidFormat {
                    message: "Field 77H optional date must start with '/'".to_string(),
                })?;

            if let Some(version_part) = date_part.strip_prefix('/') {
                // "//YYYY" - date absent, version present
                version = Some(parse_version_year(version_part)?);
            } else {
                if date_part.len() < 8 {
                    return Err(ParseError::InvalidFormat {
                        message: format!(
                            "Field 77H date must be 8!n (YYYYMMDD), found {} characters",
                            date_part.len()
                        ),
                    });
                }
                let d = super::swift_utils::parse_date_yyyymmdd(&date_part[0..8])?;
                date = Some(d);
                if let Some(version_part) = date_part[8..].strip_prefix("//") {
                    version = Some(parse_version_year(version_part)?);
                } else if !date_part[8..].is_empty() {
                    return Err(ParseError::InvalidFormat {
                        message: "Field 77H has trailing characters after date".to_string(),
                    });
                }
            }
        }

        Ok(Field77H {
            agreement_type: agreement_type.to_string(),
            date,
            version,
        })
    }

    fn to_swift_string(&self) -> String {
        let mut result = format!(":77H:{}", self.agreement_type);
        if let Some(ref d) = self.date {
            result.push('/');
            result.push_str(&d.format("%Y%m%d").to_string());
        }
        if let Some(ref v) = self.version {
            result.push_str("//");
            result.push_str(v);
        }
        result
    }
}

fn parse_version_year(input: &str) -> crate::Result<String> {
    if input.len() != 4 || !input.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidFormat {
            message: "Field 77H version must be 4!n (YYYY)".to_string(),
        });
    }
    Ok(input.to_string())
}

/// **Field 77D: Terms and Conditions**
///
/// Specifies the underlying legal agreement; may refer to master agreements
/// put in place on a bilateral basis, local regulations or specific conditions
/// applicable to the trade (MT300 sequence A).
///
/// **Format:** `6*35x` (Narrative)
/// **Constraints:** T70 - /FIX/, /SETC/, /SRCE/ or /VALD/ must not be present
/// at the start of any line.
///
/// **Example:**
/// ```text
/// :77D:BILATERAL AGREEMENT DATED 1 JULY 2015
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field77D {
    /// Narrative lines (max 6 lines, 35 chars each)
    pub narrative: Vec<String>,
}

impl SwiftField for Field77D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        if lines.is_empty() || lines.len() > 6 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 77D allows a maximum of 6 lines, found {}",
                    lines.len()
                ),
            });
        }

        for line in &lines {
            // T70
            for code in ["/FIX/", "/SETC/", "/SRCE/", "/VALD/"] {
                if line.starts_with(code) {
                    return Err(ParseError::InvalidFormat {
                        message: format!("Field 77D line must not start with {} (T70)", code),
                    });
                }
            }
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 77D lines must not exceed 35 characters".to_string(),
                });
            }
        }

        Ok(Field77D {
            narrative: lines.iter().map(|l| l.to_string()).collect(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":77D:{}", self.narrative.join("\n"))
    }
}

#[cfg(test)]
mod tests_77_mt300 {
    use super::*;

    #[test]
    fn test_field77h_parse() {
        let field = Field77H::parse("ISDA").unwrap();
        assert_eq!(field.agreement_type, "ISDA");
        assert!(field.date.is_none());
        assert_eq!(field.to_swift_string(), ":77H:ISDA");

        let field = Field77H::parse("ISDA/20150701//2018").unwrap();
        assert!(field.date.is_some());
        assert_eq!(field.version.as_deref(), Some("2018"));
        assert_eq!(field.to_swift_string(), ":77H:ISDA/20150701//2018");

        // T47: invalid code
        assert!(Field77H::parse("XXXXXX").is_err());
        assert!(Field77H::parse("ISD").is_err());
        // T50: invalid date/version
        assert!(Field77H::parse("ISDA/20151301").is_err());
        assert!(Field77H::parse("ISDA//20X8").is_err());
    }

    #[test]
    fn test_field77d_parse() {
        let field = Field77D::parse("BILATERAL AGREEMENT").unwrap();
        assert_eq!(field.narrative, vec!["BILATERAL AGREEMENT"]);

        let field = Field77D::parse("LINE ONE\nLINE TWO").unwrap();
        assert_eq!(field.narrative.len(), 2);
        assert_eq!(field.to_swift_string(), ":77D:LINE ONE\nLINE TWO");

        // T70
        assert!(Field77D::parse("/FIX/something").is_err());
        assert!(Field77D::parse("OK\n/SETC/x").is_err());

        // Line limit
        assert!(Field77D::parse("1\n2\n3\n4\n5\n6\n7").is_err());
        assert!(Field77D::parse(&"A".repeat(36)).is_err());
    }
}
