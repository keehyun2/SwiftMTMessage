use super::swift_utils::parse_date_yyyymmdd;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Shared timestamp components for fields 98D/98G/98H.
///
/// Format (98D/98G): `8!n6!n[,3n][/[N]2!n[2!n]]`
/// Format (98H): `6!n[,3n][/[N]2!n[2!n]]`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct TimestampComponents {
    /// Date (8!n YYYYMMDD) - absent for 98H
    #[serde(
        default,
        with = "option_date_string",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "jsonschema", schemars(with = "Option<String>"))]
    pub date: Option<NaiveDate>,
    /// Time (6!n HHMMSS)
    pub time: String,
    /// Optional decimals of a second (,3n)
    pub decimals: Option<String>,
    /// Optional UTC offset: sign 'N' plus 2 or 4 digits (e.g. N05, N0530)
    pub utc_offset: Option<String>,
}

// Serde helper for Option<NaiveDate>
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

fn parse_time_hhmmss(s: &str, field_name: &str) -> Result<(), ParseError> {
    if s.len() != 6 || !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidFormat {
            message: format!("{} time must be 6!n (HHMMSS)", field_name),
        });
    }
    let hh: u32 = s[0..2].parse().map_err(|_| ParseError::InvalidFormat {
        message: format!("{} time must be valid HHMMSS (T38)", field_name),
    })?;
    let mm: u32 = s[2..4].parse().map_err(|_| ParseError::InvalidFormat {
        message: format!("{} time must be valid HHMMSS (T38)", field_name),
    })?;
    let ss: u32 = s[4..6].parse().map_err(|_| ParseError::InvalidFormat {
        message: format!("{} time must be valid HHMMSS (T38)", field_name),
    })?;
    if hh > 23 || mm > 59 || ss > 59 {
        return Err(ParseError::InvalidFormat {
            message: format!("{} time must be valid HHMMSS (T38)", field_name),
        });
    }
    Ok(())
}

/// Parse the optional `[,3n][/[N]2!n[2!n]]` tail of a timestamp field.
/// `input` is the remainder after date and time; returns (decimals, offset).
fn parse_timestamp_tail(
    input: &str,
    field_name: &str,
) -> Result<(Option<String>, Option<String>), ParseError> {
    let mut decimals = None;
    let mut utc_offset = None;
    let mut rest = input;

    if let Some(after_comma) = rest.strip_prefix(',') {
        let digit_count = after_comma
            .bytes()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if !(1..=3).contains(&digit_count) {
            return Err(ParseError::InvalidFormat {
                message: format!("{} decimals must be ,3n (1 to 3 digits)", field_name),
            });
        }
        decimals = Some(after_comma[..digit_count].to_string());
        rest = &after_comma[digit_count..];
    }

    if let Some(offset_part) = rest.strip_prefix('/') {
        let (sign, digits_part) = if let Some(d) = offset_part.strip_prefix('N') {
            ('N', d)
        } else {
            (' ', offset_part)
        };
        if !(digits_part.len() == 2 || digits_part.len() == 4)
            || !digits_part.chars().all(|c| c.is_ascii_digit())
        {
            return Err(ParseError::InvalidFormat {
                message: format!("{} UTC indicator must be [N]2!n[2!n] (T39)", field_name),
            });
        }
        // T39: UTC Indicator must be a valid time expressed as HH[MM]
        let hh: u32 = digits_part[0..2]
            .parse()
            .map_err(|_| ParseError::InvalidFormat {
                message: format!("{} UTC indicator must be valid HH[MM] (T39)", field_name),
            })?;
        let mm: u32 = if digits_part.len() == 4 {
            digits_part[2..4]
                .parse()
                .map_err(|_| ParseError::InvalidFormat {
                    message: format!("{} UTC indicator must be valid HH[MM] (T39)", field_name),
                })?
        } else {
            0
        };
        if hh > 23 || mm > 59 {
            return Err(ParseError::InvalidFormat {
                message: format!("{} UTC indicator must be valid HH[MM] (T39)", field_name),
            });
        }
        // T14: sign must not be used when UTC indicator is all zeroes
        if sign == 'N' && digits_part.chars().all(|c| c == '0') {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "{} sign N must not be used when UTC indicator is zero (T14)",
                    field_name
                ),
            });
        }
        let mut offset = String::new();
        if sign == 'N' {
            offset.push('N');
        }
        offset.push_str(digits_part);
        utc_offset = Some(offset);
    } else if !rest.is_empty() {
        return Err(ParseError::InvalidFormat {
            message: format!("{} has an invalid format", field_name),
        });
    }

    Ok((decimals, utc_offset))
}

fn format_timestamp_tail(decimals: &Option<String>, utc_offset: &Option<String>) -> String {
    let mut result = String::new();
    if let Some(d) = decimals {
        result.push(',');
        result.push_str(d);
    }
    if let Some(o) = utc_offset {
        result.push('/');
        result.push_str(o);
    }
    result
}

/// **Field 98D: Execution Timestamp**
///
/// Date and time of the execution of the transaction in UTC.
///
/// **Format:** `8!n6!n[,3n][/[N]2!n[2!n]]` (Date)(Time)(Decimals)(UTC Indicator)
/// **Constraints:** T50 (date), T38 (HHMMSS), T39 (UTC HH[MM]), T14 (no
/// sign N for zero offset).
///
/// **Example:**
/// ```text
/// :98D:20161121103215
/// :98D:20161121103215,123/N0530
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field98D {
    /// Timestamp components (date + time + optional parts)
    #[serde(flatten)]
    pub timestamp: TimestampComponents,
}

impl SwiftField for Field98D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() < 14 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 98D must be 8!n6!n[,3n][/[N]2!n[2!n]], found {} characters",
                    input.len()
                ),
            });
        }
        let date = parse_date_yyyymmdd(&input[0..8])?;
        let time = &input[8..14];
        parse_time_hhmmss(time, "Field 98D")?;
        let (decimals, utc_offset) = parse_timestamp_tail(&input[14..], "Field 98D")?;
        Ok(Field98D {
            timestamp: TimestampComponents {
                date: Some(date),
                time: time.to_string(),
                decimals,
                utc_offset,
            },
        })
    }

    fn to_swift_string(&self) -> String {
        let date = self
            .timestamp
            .date
            .map(|d| d.format("%Y%m%d").to_string())
            .unwrap_or_default();
        format!(
            ":98D:{}{}{}",
            date,
            self.timestamp.time,
            format_timestamp_tail(&self.timestamp.decimals, &self.timestamp.utc_offset)
        )
    }
}

/// **Field 98G: Confirmation Timestamp**
///
/// Date and time of the confirmation of the trade in UTC.
///
/// **Format:** `8!n6!n[,3n][/[N]2!n[2!n]]` (Date)(Time)(Decimals)(UTC Indicator)
///
/// **Example:**
/// ```text
/// :98G:20161121103215
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field98G {
    /// Timestamp components (date + time + optional parts)
    #[serde(flatten)]
    pub timestamp: TimestampComponents,
}

impl SwiftField for Field98G {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() < 14 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 98G must be 8!n6!n[,3n][/[N]2!n[2!n]], found {} characters",
                    input.len()
                ),
            });
        }
        let date = parse_date_yyyymmdd(&input[0..8])?;
        let time = &input[8..14];
        parse_time_hhmmss(time, "Field 98G")?;
        let (decimals, utc_offset) = parse_timestamp_tail(&input[14..], "Field 98G")?;
        Ok(Field98G {
            timestamp: TimestampComponents {
                date: Some(date),
                time: time.to_string(),
                decimals,
                utc_offset,
            },
        })
    }

    fn to_swift_string(&self) -> String {
        let date = self
            .timestamp
            .date
            .map(|d| d.format("%Y%m%d").to_string())
            .unwrap_or_default();
        format!(
            ":98G:{}{}{}",
            date,
            self.timestamp.time,
            format_timestamp_tail(&self.timestamp.decimals, &self.timestamp.utc_offset)
        )
    }
}

/// **Field 98H: Clearing Timestamp**
///
/// Time at which the CCP has legally taken on the clearing of the trade in
/// UTC.
///
/// **Format:** `6!n[,3n][/[N]2!n[2!n]]` (Time)(Decimals)(UTC Indicator)
///
/// **Example:**
/// ```text
/// :98H:103215
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field98H {
    /// Timestamp components (time + optional parts, no date)
    #[serde(flatten)]
    pub timestamp: TimestampComponents,
}

impl SwiftField for Field98H {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() < 6 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 98H must be 6!n[,3n][/[N]2!n[2!n]], found {} characters",
                    input.len()
                ),
            });
        }
        let time = &input[0..6];
        parse_time_hhmmss(time, "Field 98H")?;
        let (decimals, utc_offset) = parse_timestamp_tail(&input[6..], "Field 98H")?;
        Ok(Field98H {
            timestamp: TimestampComponents {
                date: None,
                time: time.to_string(),
                decimals,
                utc_offset,
            },
        })
    }

    fn to_swift_string(&self) -> String {
        format!(
            ":98H:{}{}",
            self.timestamp.time,
            format_timestamp_tail(&self.timestamp.decimals, &self.timestamp.utc_offset)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field98d_parse() {
        let field = Field98D::parse("20161121103215").unwrap();
        assert!(field.timestamp.date.is_some());
        assert_eq!(field.timestamp.time, "103215");
        assert_eq!(field.to_swift_string(), ":98D:20161121103215");

        let field = Field98D::parse("20161121103215,123/N0530").unwrap();
        assert_eq!(field.timestamp.decimals.as_deref(), Some("123"));
        assert_eq!(field.timestamp.utc_offset.as_deref(), Some("N0530"));
        assert_eq!(field.to_swift_string(), ":98D:20161121103215,123/N0530");

        // Decimals ,3n allows 1, 2, or 3 digits
        let field = Field98D::parse("20161121103215,1").unwrap();
        assert_eq!(field.timestamp.decimals.as_deref(), Some("1"));
        assert_eq!(field.to_swift_string(), ":98D:20161121103215,1");

        let field = Field98D::parse("20161121103215,12/N05").unwrap();
        assert_eq!(field.timestamp.decimals.as_deref(), Some("12"));
        assert_eq!(field.timestamp.utc_offset.as_deref(), Some("N05"));

        // UTC offset without sign
        let field = Field98D::parse("20161121103215/0530").unwrap();
        assert_eq!(field.timestamp.utc_offset.as_deref(), Some("0530"));
    }

    #[test]
    fn test_field98d_invalid() {
        // Too short
        assert!(Field98D::parse("2016112110321").is_err());

        // Invalid date
        assert!(Field98D::parse("20161321103215").is_err());

        // Invalid time
        assert!(Field98D::parse("20161121243215").is_err());
        assert!(Field98D::parse("2016112110326").is_err());

        // Bad decimals (0 digits or >3 digits)
        assert!(Field98D::parse("20161121103215,").is_err());
        assert!(Field98D::parse("20161121103215,1234").is_err());

        // T14: sign with zero offset
        assert!(Field98D::parse("20161121103215/N0000").is_err());
        assert!(Field98D::parse("20161121103215/N00").is_err());

        // Bad UTC indicator (length & T39 HH/MM bounds)
        assert!(Field98D::parse("20161121103215/N053").is_err());
        assert!(Field98D::parse("20161121103215/2400").is_err());
        assert!(Field98D::parse("20161121103215/0560").is_err());
    }

    #[test]
    fn test_field98g_parse() {
        let field = Field98G::parse("20161121103215").unwrap();
        assert_eq!(field.to_swift_string(), ":98G:20161121103215");
    }

    #[test]
    fn test_field98h_parse() {
        let field = Field98H::parse("103215").unwrap();
        assert!(field.timestamp.date.is_none());
        assert_eq!(field.to_swift_string(), ":98H:103215");

        let field = Field98H::parse("103215,500/N01").unwrap();
        assert_eq!(field.to_swift_string(), ":98H:103215,500/N01");

        assert!(Field98H::parse("10321").is_err());
        assert!(Field98H::parse("20161121103215").is_err()); // no date allowed
    }
}
