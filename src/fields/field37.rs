use super::swift_utils::parse_amount;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 37H: Interest Rate**
///
/// Specifies interest rates for financial instruments, typically expressed as percentage.
/// Supports negative rates for low interest rate environments.
///
/// **Format:** `1!a[N]12d` (indicator + optional N for negative + rate)
/// **Constraints:** C (Credit) or D (Debit) indicator, rate with comma separator
///
/// **Example:**
/// ```text
/// :37H:C2,5000
/// :37H:CN0,2500
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field37H {
    /// Rate type indicator: 'C' (Credit) or 'D' (Debit)
    pub rate_indicator: char,

    /// Negative rate indicator (Some(true) if rate is negative)
    pub is_negative: Option<bool>,

    /// Interest rate value (e.g., 2.5000 = 2.5%)
    pub rate: f64,
}

impl SwiftField for Field37H {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let mut remaining = input;

        // Parse rate indicator (1!a)
        if remaining.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field37H requires rate indicator".to_string(),
            });
        }

        let rate_indicator = remaining.chars().next().unwrap();
        if rate_indicator != 'C' && rate_indicator != 'D' {
            return Err(ParseError::InvalidFormat {
                message: "Field37H rate indicator must be 'C' or 'D'".to_string(),
            });
        }
        remaining = &remaining[1..];

        // Parse optional negative indicator ([1!a])
        let is_negative = if remaining.starts_with('N') {
            remaining = &remaining[1..];
            Some(true)
        } else {
            None
        };

        // Parse rate value (12d)
        if remaining.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field37H requires rate value".to_string(),
            });
        }

        let rate = if is_negative.is_some() {
            -parse_amount(remaining)?
        } else {
            parse_amount(remaining)?
        };

        Ok(Field37H {
            rate_indicator,
            is_negative,
            rate,
        })
    }

    fn to_swift_string(&self) -> String {
        let negative_indicator = if self.is_negative.is_some() { "N" } else { "" };
        let rate_str = format!("{:.4}", self.rate.abs()).replace('.', ",");
        format!(
            ":37H:{}{}{}",
            self.rate_indicator, negative_indicator, rate_str
        )
    }
}

/// Parse a `12d` rate string with mandatory decimal comma (T40, T43).
fn parse_12d_rate(input: &str, field_name: &str) -> crate::Result<f64> {
    if input.is_empty() || input.len() > 12 {
        return Err(ParseError::InvalidFormat {
            message: format!(
                "{} rate must be 1 to 12 characters, found {}",
                field_name,
                input.len()
            ),
        });
    }
    if input.matches(',').count() != 1
        || input.starts_with(',')
        || !input.chars().all(|c| c.is_ascii_digit() || c == ',')
    {
        return Err(ParseError::InvalidFormat {
            message: format!(
                "{} rate must be 12d with integer digit and mandatory decimal comma, found '{}'",
                field_name, input
            ),
        });
    }
    parse_amount(input)
}

fn format_12d_rate(rate: f64) -> String {
    let s = format!("{}", rate.abs()).replace('.', ",");
    if s.contains(',') {
        s
    } else {
        format!("{},", s)
    }
}

/// **Field 37G: Interest Rate**
///
/// Specifies the interest rate for a fixed loan/deposit confirmation
/// (MT320 sequence B). Negative rates are prefixed with `N`.
///
/// **Format:** `[N]12d` (Sign)(Rate)
/// **Constraints:** T40/T43 (integer digit + mandatory decimal comma, max 12d),
/// T14 (`N` must not be present when rate is zero).
///
/// **Example:**
/// ```text
/// :37G:4,2
/// :37G:N0,25
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field37G {
    /// Sign: true when the leading 'N' is present (negative interest rate)
    pub negative: bool,
    /// Interest rate magnitude (e.g. 4.2 for 4.2%)
    pub rate: f64,
}

impl SwiftField for Field37G {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let (negative, rest) = if let Some(stripped) = input.strip_prefix('N') {
            (true, stripped)
        } else {
            (false, input)
        };

        let rate = parse_12d_rate(rest, "Field 37G")?;
        if negative && rate == 0.0 {
            return Err(ParseError::InvalidFormat {
                message: "Field 37G sign must not be present when rate is zero (T14)".to_string(),
            });
        }

        Ok(Field37G { negative, rate })
    }

    fn to_swift_string(&self) -> String {
        let sign = if self.negative { "N" } else { "" };
        format!(":37G:{}{}", sign, format_12d_rate(self.rate))
    }
}

/// **Field 37L: Tax Rate**
///
/// Specifies the tax percentage in MT320 sequence G (Tax Information).
///
/// **Format:** `12d` (Rate)
/// **Constraints:** T40/T43 (integer digit + mandatory decimal comma, max 12d).
///
/// **Example:**
/// ```text
/// :37L:15,5
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field37L {
    /// Tax rate percentage
    pub rate: f64,
}

impl SwiftField for Field37L {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let rate = parse_12d_rate(input, "Field 37L")?;
        Ok(Field37L { rate })
    }

    fn to_swift_string(&self) -> String {
        format!(":37L:{}", format_12d_rate(self.rate))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field37h_parse() {
        // Test positive credit rate
        let field = Field37H::parse("C2,5000").unwrap();
        assert_eq!(field.rate_indicator, 'C');
        assert_eq!(field.is_negative, None);
        assert_eq!(field.rate, 2.5);

        // Test positive debit rate
        let field = Field37H::parse("D3,7500").unwrap();
        assert_eq!(field.rate_indicator, 'D');
        assert_eq!(field.is_negative, None);
        assert_eq!(field.rate, 3.75);

        // Test negative credit rate
        let field = Field37H::parse("CN0,2500").unwrap();
        assert_eq!(field.rate_indicator, 'C');
        assert_eq!(field.is_negative, Some(true));
        assert_eq!(field.rate, -0.25);
    }

    #[test]
    fn test_field37h_to_swift_string() {
        let field = Field37H {
            rate_indicator: 'C',
            is_negative: None,
            rate: 2.5,
        };
        assert_eq!(field.to_swift_string(), ":37H:C2,5000");

        let field = Field37H {
            rate_indicator: 'D',
            is_negative: None,
            rate: 3.75,
        };
        assert_eq!(field.to_swift_string(), ":37H:D3,7500");

        let field = Field37H {
            rate_indicator: 'C',
            is_negative: Some(true),
            rate: -0.25,
        };
        assert_eq!(field.to_swift_string(), ":37H:CN0,2500");
    }

    #[test]
    fn test_field37h_parse_invalid() {
        // Invalid rate indicator
        assert!(Field37H::parse("X2,5000").is_err());

        // Missing rate
        assert!(Field37H::parse("C").is_err());

        // Invalid rate format
        assert!(Field37H::parse("Cabc").is_err());

        // Empty input
        assert!(Field37H::parse("").is_err());
    }

    #[test]
    fn test_field37g_parse() {
        let field = Field37G::parse("4,2").unwrap();
        assert!(!field.negative);
        assert_eq!(field.rate, 4.2);
        assert_eq!(field.to_swift_string(), ":37G:4,2");

        let field = Field37G::parse("4,").unwrap();
        assert_eq!(field.rate, 4.0);
        assert_eq!(field.to_swift_string(), ":37G:4,");

        let field = Field37G::parse("0,").unwrap();
        assert!(!field.negative);
        assert_eq!(field.rate, 0.0);
        assert_eq!(field.to_swift_string(), ":37G:0,");

        let field = Field37G::parse("N0,25").unwrap();
        assert!(field.negative);
        assert_eq!(field.rate, 0.25);
        assert_eq!(field.to_swift_string(), ":37G:N0,25");

        // T14: N on zero rate rejected
        assert!(Field37G::parse("N0,").is_err());
        assert!(Field37G::parse("N0,00").is_err());
        // Missing comma, leading comma, >12 chars, minus sign
        assert!(Field37G::parse("4").is_err());
        assert!(Field37G::parse(",5").is_err());
        assert!(Field37G::parse("-4,2").is_err());
        assert!(Field37G::parse("1234567890123").is_err());

        // 12d length boundary & malformed variants
        assert!(Field37G::parse("12345678901,").is_ok());
        assert!(Field37G::parse("N12345678901,").is_ok());
        assert!(Field37G::parse("N123456789012,").is_err());
        assert!(Field37G::parse("1,2,3").is_err());
        assert!(Field37G::parse("NN1,5").is_err());
        assert!(Field37G::parse("1.5").is_err());
        assert!(Field37G::parse("+1,5").is_err());
        assert!(Field37G::parse("N").is_err());
    }

    #[test]
    fn test_field37l_parse() {
        let field = Field37L::parse("15,5").unwrap();
        assert_eq!(field.rate, 15.5);
        assert_eq!(field.to_swift_string(), ":37L:15,5");

        let field = Field37L::parse("20,").unwrap();
        assert_eq!(field.to_swift_string(), ":37L:20,");

        assert!(Field37L::parse("N15,5").is_err());
        assert!(Field37L::parse("15").is_err());
        assert!(Field37L::parse("").is_err());
    }
}
