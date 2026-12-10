use super::swift_utils::{parse_exact_length, parse_max_length, parse_swift_digits};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 14S: Settlement Rate Source**
///
/// Specifies the rate source for the settlement of a non-deliverable or
/// cash-settled trade, with an optional time and location for the settlement.
///
/// **Format:** `3!a2n[/4!n/4!c]` (Rate Source)(Time and Location)
/// **Constraints:** Time must be valid HHMM (T38). Maximum 2 occurrences per
/// message (T10) - enforced at message level.
///
/// **Example:**
/// ```text
/// :14S:EMT00
/// :14S:GBP03/1614LDN2
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field14S {
    /// Rate source code (3!a + 2n, e.g. EMT00)
    pub rate_source: String,

    /// Optional time (4!n, HHMM)
    pub time: Option<String>,

    /// Optional location (4!c)
    pub location: Option<String>,
}

impl SwiftField for Field14S {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Format: 3!a2n[/4!n/4!c]
        let (rate_source_str, opt_part) = match input.split_once('/') {
            Some((rs, rest)) => (rs, Some(rest)),
            None => (input, None),
        };

        // Rate source: 3!a + 2n (4 or 5 characters: 3 uppercase letters + 1 or 2 digits)
        if rate_source_str.len() < 4 || rate_source_str.len() > 5 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 14S rate source must be 3!a2n (4 or 5 characters), found {}",
                    rate_source_str.len()
                ),
            });
        }

        if !rate_source_str[0..3]
            .chars()
            .all(|c| c.is_ascii_uppercase())
            || !rate_source_str[3..].chars().all(|c| c.is_ascii_digit())
        {
            return Err(ParseError::InvalidFormat {
                message: "Field 14S rate source must be 3!a2n (3 uppercase letters + 1-2 digits)"
                    .to_string(),
            });
        }
        let rate_source = rate_source_str.to_string();

        let mut time = None;
        let mut location = None;

        // Optional /4!n/4!c time and location (both required when '/' is present)
        if let Some(rest) = opt_part {
            let parts: Vec<&str> = rest.split('/').collect();
            if parts.len() != 2 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 14S optional part must be /4!n/4!c".to_string(),
                });
            }

            // First part: time 4!n (T38)
            let t = parse_exact_length(parts[0], 4, "Field 14S time")?;
            parse_swift_digits(&t, "Field 14S time")?;
            let hh: u32 = t[0..2].parse().map_err(|_| ParseError::InvalidFormat {
                message: "Field 14S time must be valid HHMM".to_string(),
            })?;
            let mm: u32 = t[2..4].parse().map_err(|_| ParseError::InvalidFormat {
                message: "Field 14S time must be valid HHMM".to_string(),
            })?;
            if hh > 23 || mm > 59 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 14S time must be valid HHMM".to_string(),
                });
            }
            time = Some(t);

            // Second part: location 4!c (4 uppercase alphanumeric characters)
            let loc = parse_exact_length(parts[1], 4, "Field 14S location")?;
            if !loc
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                return Err(ParseError::InvalidFormat {
                    message: "Field 14S location must be 4!c (uppercase alphanumeric)".to_string(),
                });
            }
            location = Some(loc);
        }

        Ok(Field14S {
            rate_source,
            time,
            location,
        })
    }

    fn to_swift_string(&self) -> String {
        let mut result = format!(":14S:{}", self.rate_source);
        if let Some(ref t) = self.time {
            result.push('/');
            result.push_str(t);
            if let Some(ref loc) = self.location {
                result.push('/');
                result.push_str(loc);
            }
        }
        result
    }
}

/// **Field 14C: Year of Definitions**
///
/// Specifies the year of the version of the Agreement's Definitions applicable
/// to the FX confirmation (default: 1998 FX and Currency Option Definitions).
///
/// **Format:** `4!n` (Year)
///
/// **Example:**
/// ```text
/// :14C:1998
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field14C {
    /// Year (4!n)
    pub year: String,
}

impl SwiftField for Field14C {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let year = parse_exact_length(input, 4, "Field 14C year")?;
        parse_swift_digits(&year, "Field 14C year")?;
        Ok(Field14C { year })
    }

    fn to_swift_string(&self) -> String {
        format!(":14C:{}", self.year)
    }
}

/// **Field 14E: Clearing or Settlement Session**
///
/// The session or service in which a market infrastructure should process a
/// trade for clearing, settlement or other purposes.
///
/// **Format:** `35x` (Reference)
///
/// **Example:**
/// ```text
/// :14E:CLSSESSION1
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field14E {
    /// Session or service reference (max 35 chars)
    pub reference: String,
}

impl SwiftField for Field14E {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let reference = parse_max_length(input, 35, "Field 14E reference")?;
        Ok(Field14E { reference })
    }

    fn to_swift_string(&self) -> String {
        format!(":14E:{}", self.reference)
    }
}

/// **Field 14D: Day Count Fraction**
///
/// Specifies the number of days taken into account for the calculation of
/// interest as per ISDA definitions (MT320 sequence B).
///
/// **Format:** `7x` (Code)
/// **Codes:** `30E/360`, `360/360`, `ACT/360`, `ACT/365`, `AFI/365` (T36).
///
/// **Example:**
/// ```text
/// :14D:360/360
/// :14D:ACT/360
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field14D {
    /// Day count fraction code (T36)
    pub day_count_fraction: String,
}

impl SwiftField for Field14D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 5] = ["30E/360", "360/360", "ACT/360", "ACT/365", "AFI/365"];
        if !CODES.contains(&input) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 14D must be one of 30E/360, 360/360, ACT/360, ACT/365, AFI/365 (T36), found '{}'",
                    input
                ),
            });
        }
        Ok(Field14D {
            day_count_fraction: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":14D:{}", self.day_count_fraction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field14s_parse_valid() {
        let field = Field14S::parse("EMT00").unwrap();
        assert_eq!(field.rate_source, "EMT00");
        assert!(field.time.is_none());

        // 2n allows 1 digit as well as 2 digits
        let field = Field14S::parse("GBP3").unwrap();
        assert_eq!(field.rate_source, "GBP3");
        assert_eq!(field.to_swift_string(), ":14S:GBP3");

        let field = Field14S::parse("GBP03/1614/LDN2").unwrap();
        assert_eq!(field.rate_source, "GBP03");
        assert_eq!(field.time.as_deref(), Some("1614"));
        assert_eq!(field.location.as_deref(), Some("LDN2"));
    }

    #[test]
    fn test_field14s_parse_invalid() {
        // Wrong length
        assert!(Field14S::parse("EMT").is_err());
        assert!(Field14S::parse("EMT001").is_err());

        // Wrong pattern
        assert!(Field14S::parse("EMTXY").is_err());
        assert!(Field14S::parse("12345").is_err());

        // Missing slash for optional part
        assert!(Field14S::parse("EMT001614").is_err());

        // Time without location is not allowed by [/4!n/4!c]
        assert!(Field14S::parse("EMT00/1614").is_err());

        // Invalid time
        assert!(Field14S::parse("EMT00/2400/LDN2").is_err());
        assert!(Field14S::parse("EMT00/1670/LDN2").is_err());

        // Invalid location charset
        assert!(Field14S::parse("EMT00/1614/ldn2").is_err());

        // Too many parts
        assert!(Field14S::parse("EMT00/1614/LDN2/X").is_err());
    }

    #[test]
    fn test_field14s_to_swift_string() {
        let field = Field14S::parse("EMT00").unwrap();
        assert_eq!(field.to_swift_string(), ":14S:EMT00");

        let field = Field14S::parse("GBP03/1614/LDN2").unwrap();
        assert_eq!(field.to_swift_string(), ":14S:GBP03/1614/LDN2");
    }

    #[test]
    fn test_field14c_parse() {
        let field = Field14C::parse("1998").unwrap();
        assert_eq!(field.year, "1998");

        assert!(Field14C::parse("199").is_err());
        assert!(Field14C::parse("19X8").is_err());
    }

    #[test]
    fn test_field14c_to_swift_string() {
        let field = Field14C {
            year: "1998".to_string(),
        };
        assert_eq!(field.to_swift_string(), ":14C:1998");
    }

    #[test]
    fn test_field14e_parse() {
        let field = Field14E::parse("CLSSESSION1").unwrap();
        assert_eq!(field.reference, "CLSSESSION1");

        // Max 35 chars
        let long = "A".repeat(36);
        assert!(Field14E::parse(&long).is_err());
    }

    #[test]
    fn test_field14d_parse() {
        for code in ["30E/360", "360/360", "ACT/360", "ACT/365", "AFI/365"] {
            let field = Field14D::parse(code).unwrap();
            assert_eq!(field.day_count_fraction, code);
            assert_eq!(field.to_swift_string(), format!(":14D:{}", code));
        }

        assert!(Field14D::parse("ACT/ACT").is_err());
        assert!(Field14D::parse("").is_err());
    }
}
