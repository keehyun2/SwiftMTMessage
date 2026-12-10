use super::swift_utils::{parse_amount, parse_currency};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 34F: Floor Limit**
///
/// Specifies floor limit amount and currency for automatic processing thresholds.
///
/// **Format:** `3!a[1!a]15d` (currency + optional D/C indicator + amount)
/// **Constraints:** Valid ISO 4217 currency, positive amount, indicator must be D (Debit) or C (Credit)
///
/// **Example:**
/// ```text
/// :34F:USD5000,00
/// :34F:USDD2500,00
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field34F {
    /// ISO 4217 currency code (e.g., USD, EUR, GBP)
    pub currency: String,

    /// Optional indicator: 'D' (Debit) or 'C' (Credit)
    pub indicator: Option<char>,

    /// Floor limit amount (positive)
    pub amount: f64,
}

impl SwiftField for Field34F {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Field34F format: 3!a[1!a]15d (currency + optional indicator + amount)
        if input.len() < 4 {
            // Minimum: 3 chars currency + 1 digit amount
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34F must be at least 4 characters, found {}",
                    input.len()
                ),
            });
        }

        // Parse currency code (first 3 characters)
        let currency = parse_currency(&input[0..3])?;

        // Check for optional indicator (4th character might be D or C)
        let (indicator, amount_start) = if input.len() > 3 {
            let fourth_char = input.chars().nth(3).unwrap();
            if fourth_char == 'D' || fourth_char == 'C' {
                (Some(fourth_char), 4)
            } else {
                (None, 3)
            }
        } else {
            (None, 3)
        };

        // Parse amount (remaining characters)
        let amount_str = &input[amount_start..];
        if amount_str.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 34F amount cannot be empty".to_string(),
            });
        }

        let amount = parse_amount(amount_str)?;

        // Amount must be positive
        if amount <= 0.0 {
            return Err(ParseError::InvalidFormat {
                message: "Field 34F amount must be greater than zero".to_string(),
            });
        }

        Ok(Field34F {
            currency,
            indicator,
            amount,
        })
    }

    fn to_swift_string(&self) -> String {
        let indicator_str = self.indicator.map_or(String::new(), |c| c.to_string());
        format!(
            ":34F:{}{}{}",
            self.currency,
            indicator_str,
            super::swift_utils::format_swift_amount(self.amount, 2)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field34f_valid() {
        // Without indicator
        let field = Field34F::parse("USD5000,00").unwrap();
        assert_eq!(field.currency, "USD");
        assert_eq!(field.indicator, None);
        assert_eq!(field.amount, 5000.00);
        assert_eq!(field.to_swift_string(), ":34F:USD5000,00");

        // With D indicator
        let field = Field34F::parse("USDD2500,00").unwrap();
        assert_eq!(field.currency, "USD");
        assert_eq!(field.indicator, Some('D'));
        assert_eq!(field.amount, 2500.00);

        // With C indicator
        let field = Field34F::parse("EURC1000,00").unwrap();
        assert_eq!(field.currency, "EUR");
        assert_eq!(field.indicator, Some('C'));
        assert_eq!(field.amount, 1000.00);

        // Large amount without indicator
        let field = Field34F::parse("GBP10000,00").unwrap();
        assert_eq!(field.currency, "GBP");
        assert_eq!(field.indicator, None);
        assert_eq!(field.amount, 10000.00);
    }

    #[test]
    fn test_field34f_invalid() {
        // Invalid currency
        assert!(Field34F::parse("12A100").is_err());
        assert!(Field34F::parse("US100").is_err());

        // Invalid indicator
        assert!(Field34F::parse("USDX100").is_err());

        // Zero amount
        assert!(Field34F::parse("USD0").is_err());
        assert!(Field34F::parse("USDD0").is_err());

        // Negative amount
        assert!(Field34F::parse("USD-100").is_err());

        // Missing amount
        assert!(Field34F::parse("USD").is_err());
        assert!(Field34F::parse("USDD").is_err());
    }
}

/// **Field 34C: Commission and Fees**
///
/// Type of commission with either the currency and amount of the commission
/// or the rate (percentage) used to calculate the amount. May be repeated to
/// provide a breakdown of charges (MT300 sequence E).
///
/// **Format:** `4!c/[N]3!a15d` (Commission Type)(Sign)(Currency/Percent)(Amount/Rate)
/// **Constraints:** Currency/Percent must be a valid ISO 4217 currency code
/// or the code PCT (T52); C03/T40/T43 decimals; T14 (no sign when zero).
///
/// **Example:**
/// ```text
/// :34C:CHAR/GBP200,
/// :34C:EXEC/PCT0,125
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field34C {
    /// Commission type code (4!c, e.g. CHAR, EXEC, COUN)
    pub commission_type: String,
    /// Sign: true when the leading 'N' is present (negative charge)
    pub negative: bool,
    /// ISO 4217 currency code or PCT
    pub currency: String,
    /// Amount or rate
    pub amount: f64,
}

impl SwiftField for Field34C {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let (commission_type, rest) =
            input
                .split_once('/')
                .ok_or_else(|| ParseError::InvalidFormat {
                    message: "Field 34C must be 4!c/[N]3!a15d".to_string(),
                })?;

        if commission_type.len() != 4
            || !commission_type
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34C commission type must be 4!c, found '{}'",
                    commission_type
                ),
            });
        }

        let has_negative_sign = rest.len() >= 5
            && rest.starts_with('N')
            && rest.as_bytes()[1..4].iter().all(|b| b.is_ascii_uppercase())
            && rest.as_bytes()[4].is_ascii_digit();
        let (negative, amount_part) = if has_negative_sign {
            (true, &rest[1..])
        } else {
            (false, rest)
        };

        if amount_part.len() < 4 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34C currency/amount must be [N]3!a15d, found {} characters",
                    amount_part.len()
                ),
            });
        }

        let currency = super::swift_utils::parse_currency(&amount_part[0..3])?;
        let amount_str = &amount_part[3..];
        if amount_str.len() > 15
            || !amount_str.contains(',')
            || amount_str.starts_with(',')
            || !amount_str.chars().all(|c| c.is_ascii_digit() || c == ',')
        {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34C amount must be 15d with mandatory decimal comma, found '{}'",
                    amount_str
                ),
            });
        }
        // PCT is a percentage rate, not a currency: no currency decimals check
        let amount = if currency == "PCT" {
            super::swift_utils::parse_amount(amount_str)?
        } else {
            super::swift_utils::parse_amount_with_currency(amount_str, &currency)?
        };

        // T14: sign must not be present when amount is zero
        if negative && amount == 0.0 {
            return Err(ParseError::InvalidFormat {
                message: "Field 34C sign must not be present when amount is zero (T14)".to_string(),
            });
        }

        Ok(Field34C {
            commission_type: commission_type.to_string(),
            negative,
            currency,
            amount,
        })
    }

    fn to_swift_string(&self) -> String {
        let sign = if self.negative { "N" } else { "" };
        let amount_str = if self.currency == "PCT" {
            let s = self.amount.to_string().replace('.', ",");
            if s.contains(',') {
                s
            } else {
                format!("{},", s)
            }
        } else {
            super::swift_utils::format_swift_amount_for_currency_with_comma(
                self.amount,
                &self.currency,
            )
        };
        format!(
            ":34C:{}/{}{}{}",
            self.commission_type, sign, self.currency, amount_str
        )
    }
}

/// **Field 34E: Currency and Interest Amount**
///
/// Specifies the first, next, or final interest amount to be settled
/// (MT320 sequence B). Positive amounts are paid by party A; negative
/// amounts (sign `N`) are received by party A.
///
/// **Format:** `[N]3!a15d` (Sign)(Currency)(Amount)
/// **Constraints:** T52 (ISO 4217 currency), C03/T40/T43 (decimals with
/// mandatory comma), T14 (sign `N` not allowed when amount is zero).
///
/// **Example:**
/// ```text
/// :34E:CHF210000,
/// :34E:NCHF210000,
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field34E {
    /// Sign: true when the leading 'N' is present (received by party A)
    pub negative: bool,
    /// ISO 4217 currency code
    pub currency: String,
    /// Interest amount
    pub amount: f64,
}

impl SwiftField for Field34E {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let has_negative_sign = input.len() >= 5
            && input.starts_with('N')
            && input.as_bytes()[1..4]
                .iter()
                .all(|b| b.is_ascii_uppercase())
            && input.as_bytes()[4].is_ascii_digit();
        let (negative, rest) = if has_negative_sign {
            (true, &input[1..])
        } else {
            (false, input)
        };

        if rest.len() < 4 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34E must be [N]3!a15d, found {} characters after sign",
                    rest.len()
                ),
            });
        }

        let currency = parse_currency(&rest[0..3])?;
        let amount_str = &rest[3..];
        if amount_str.len() > 15
            || !amount_str.contains(',')
            || amount_str.starts_with(',')
            || !amount_str.chars().all(|c| c.is_ascii_digit() || c == ',')
        {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 34E amount must be 15d with mandatory decimal comma, found '{}'",
                    amount_str
                ),
            });
        }
        let amount = super::swift_utils::parse_amount_with_currency(amount_str, &currency)?;

        // T14: sign must not be present when amount is zero
        if negative && amount == 0.0 {
            return Err(ParseError::InvalidFormat {
                message: "Field 34E sign must not be present when amount is zero (T14)".to_string(),
            });
        }

        Ok(Field34E {
            negative,
            currency,
            amount,
        })
    }

    fn to_swift_string(&self) -> String {
        let sign = if self.negative { "N" } else { "" };
        format!(
            ":34E:{}{}{}",
            sign,
            self.currency,
            super::swift_utils::format_swift_amount_for_currency_with_comma(
                self.amount,
                &self.currency
            )
        )
    }
}

#[cfg(test)]
mod tests_34c_mt300 {
    use super::*;

    #[test]
    fn test_field34c_parse() {
        let field = Field34C::parse("CHAR/GBP200,").unwrap();
        assert_eq!(field.commission_type, "CHAR");
        assert!(!field.negative);
        assert_eq!(field.currency, "GBP");
        // parsed amount normalizes to currency decimal precision
        assert_eq!(field.to_swift_string(), ":34C:CHAR/GBP200,00");

        let field = Field34C::parse("EXEC/PCT0,125").unwrap();
        assert_eq!(field.currency, "PCT");

        let field = Field34C::parse("COUN/NUSD50,25").unwrap();
        assert!(field.negative);
        assert_eq!(field.to_swift_string(), ":34C:COUN/NUSD50,25");

        // PCT whole number must include mandatory decimal comma (T40/T43)
        let pct_whole = Field34C::parse("EXEC/PCT5,").unwrap();
        assert_eq!(pct_whole.to_swift_string(), ":34C:EXEC/PCT5,");
        assert!(Field34C::parse("EXEC/PCT5,").is_ok());

        // N-prefixed currencies (NOK, NZD, etc.)
        let nzd = Field34C::parse("CHAR/NZD50,25").unwrap();
        assert!(!nzd.negative);
        assert_eq!(nzd.currency, "NZD");
        assert_eq!(nzd.to_swift_string(), ":34C:CHAR/NZD50,25");

        let neg_nzd = Field34C::parse("CHAR/NNZD50,25").unwrap();
        assert!(neg_nzd.negative);
        assert_eq!(neg_nzd.currency, "NZD");
        assert_eq!(neg_nzd.to_swift_string(), ":34C:CHAR/NNZD50,25");

        // Invalid structures
        assert!(Field34C::parse("CHARGBP200,").is_err());
        assert!(Field34C::parse("CH/GBP200,").is_err());
        assert!(Field34C::parse("CHAR/NUSD0,00").is_err());
        assert!(Field34C::parse("CHAR/USD-10,00").is_err());
        assert!(Field34C::parse("CHAR/USD100").is_err());
    }

    #[test]
    fn test_field34e_parse() {
        let field = Field34E::parse("CHF210000,").unwrap();
        assert!(!field.negative);
        assert_eq!(field.currency, "CHF");
        assert_eq!(field.amount, 210000.0);
        assert_eq!(field.to_swift_string(), ":34E:CHF210000,00");

        let field = Field34E::parse("NCHF210000,").unwrap();
        assert!(field.negative);
        assert_eq!(field.currency, "CHF");
        assert_eq!(field.to_swift_string(), ":34E:NCHF210000,00");

        // Zero amount allowed without N (floating rate opening confirmation), forbidden with N (T14)
        assert!(Field34E::parse("USD0,00").is_ok());
        assert!(Field34E::parse("NUSD0,00").is_err());

        // N-prefixed currency (NOK, NZD) must not be stripped as negative sign
        let nok = Field34E::parse("NOK1234,50").unwrap();
        assert!(!nok.negative);
        assert_eq!(nok.currency, "NOK");
        let neg_nok = Field34E::parse("NNOK1234,50").unwrap();
        assert!(neg_nok.negative);
        assert_eq!(neg_nok.currency, "NOK");

        // Invalid formats
        assert!(Field34E::parse("CHF210000").is_err());
        assert!(Field34E::parse("USD-10,00").is_err());
        assert!(Field34E::parse("US10,00").is_err());

        // Zero-decimal (JPY) and 3-decimal (KWD) round-trip
        let c_jpy = Field34C::parse("CHAR/JPY5000,").unwrap();
        assert_eq!(c_jpy.to_swift_string(), ":34C:CHAR/JPY5000,");

        let e_jpy = Field34E::parse("JPY210000,").unwrap();
        assert_eq!(e_jpy.to_swift_string(), ":34E:JPY210000,");
        assert_eq!(Field34E::parse("JPY210000,").unwrap(), e_jpy);

        let e_neg_jpy = Field34E::parse("NJPY210000,").unwrap();
        assert_eq!(e_neg_jpy.to_swift_string(), ":34E:NJPY210000,");

        let e_zero_jpy = Field34E::parse("JPY0,").unwrap();
        assert_eq!(e_zero_jpy.to_swift_string(), ":34E:JPY0,");
        assert!(Field34E::parse("NJPY0,").is_err());

        let e_kwd = Field34E::parse("KWD100,125").unwrap();
        assert_eq!(e_kwd.to_swift_string(), ":34E:KWD100,125");
        assert!(Field34E::parse("KWD100,1255").is_err());
    }
}
