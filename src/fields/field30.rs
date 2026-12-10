use super::swift_utils::parse_date_yymmdd;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

/// **Field 30: Date Specifications**
///
/// Specifies various types of dates critical to transaction processing.
///
/// **Format:** `6!n` (YYMMDD) or `8!n` (YYYYMMDD for variants)
/// **Constraints:** Valid calendar date, business day conventions
///
/// **Example:**
/// ```text
/// :30:250719
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30 {
    /// Execution date (YYMMDD)
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub execution_date: NaiveDate,
}

impl SwiftField for Field30 {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let execution_date = parse_date_yymmdd(input)?;

        Ok(Field30 { execution_date })
    }

    fn to_swift_string(&self) -> String {
        format!(
            ":30:{:02}{:02}{:02}",
            self.execution_date.year() % 100,
            self.execution_date.month(),
            self.execution_date.day()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    #[test]
    fn test_field30_parse() {
        let field = Field30::parse("240719").unwrap();
        assert_eq!(field.execution_date.year(), 2024);
        assert_eq!(field.execution_date.month(), 7);
        assert_eq!(field.execution_date.day(), 19);

        // Test century logic (50-99 -> 1950-1999)
        let field = Field30::parse("991231").unwrap();
        assert_eq!(field.execution_date.year(), 1999);

        // Test century logic (00-49 -> 2000-2049)
        let field = Field30::parse("250101").unwrap();
        assert_eq!(field.execution_date.year(), 2025);
    }

    #[test]
    fn test_field30_to_swift_string() {
        let field = Field30 {
            execution_date: NaiveDate::from_ymd_opt(2024, 7, 19).unwrap(),
        };
        assert_eq!(field.to_swift_string(), ":30:240719");

        let field = Field30 {
            execution_date: NaiveDate::from_ymd_opt(1999, 12, 31).unwrap(),
        };
        assert_eq!(field.to_swift_string(), ":30:991231");
    }

    #[test]
    fn test_field30_parse_invalid() {
        // Invalid length
        assert!(Field30::parse("12345").is_err());
        assert!(Field30::parse("1234567").is_err());

        // Invalid date
        assert!(Field30::parse("240230").is_err()); // Feb 30th
        assert!(Field30::parse("241301").is_err()); // Month 13

        // Non-numeric
        assert!(Field30::parse("24071a").is_err());
    }
}

/// Shared parser for 8!n YYYYMMDD date fields (T50).
fn parse_date_yyyymmdd_field(input: &str, field_name: &str) -> crate::Result<NaiveDate> {
    super::swift_utils::parse_date_yyyymmdd(input).map_err(|e| ParseError::InvalidFormat {
        message: format!("{}: {}", field_name, e),
    })
}

fn format_date_yyyymmdd(date: &NaiveDate) -> String {
    date.format("%Y%m%d").to_string()
}

/// **Field 30T: Trade Date**
///
/// Date the transaction was agreed between party A and party B (MT300
/// sequence B).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30T:20160405
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30T {
    /// Trade date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub trade_date: NaiveDate,
}

impl SwiftField for Field30T {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let trade_date = parse_date_yyyymmdd_field(input, "Field 30T trade date")?;
        Ok(Field30T { trade_date })
    }

    fn to_swift_string(&self) -> String {
        format!(":30T:{}", format_date_yyyymmdd(&self.trade_date))
    }
}

/// **Field 30U: Valuation Date**
///
/// Valuation date for a non-deliverable or cash-settled trade (MT300
/// sequence A, rule C8).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30U:20170116
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30U {
    /// Valuation date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub valuation_date: NaiveDate,
}

impl SwiftField for Field30U {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let valuation_date = parse_date_yyyymmdd_field(input, "Field 30U valuation date")?;
        Ok(Field30U { valuation_date })
    }

    fn to_swift_string(&self) -> String {
        format!(":30U:{}", format_date_yyyymmdd(&self.valuation_date))
    }
}

/// **Field 30V: Value Date**
///
/// Value date of the transaction (MT300 sequence B).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30V:20170118
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30V {
    /// Value date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub value_date: NaiveDate,
}

impl SwiftField for Field30V {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let value_date = parse_date_yyyymmdd_field(input, "Field 30V value date")?;
        Ok(Field30V { value_date })
    }

    fn to_swift_string(&self) -> String {
        format!(":30V:{}", format_date_yyyymmdd(&self.value_date))
    }
}

/// **Field 30F: Profit and Loss Settlement Date**
///
/// Date on which any profit or loss arising from a post-trade event will be
/// settled (MT300 sequence F).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30F:20170120
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30F {
    /// Profit and loss settlement date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub settlement_date: NaiveDate,
}

impl SwiftField for Field30F {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let settlement_date = parse_date_yyyymmdd_field(input, "Field 30F settlement date")?;
        Ok(Field30F { settlement_date })
    }

    fn to_swift_string(&self) -> String {
        format!(":30F:{}", format_date_yyyymmdd(&self.settlement_date))
    }
}

/// **Field 30P: Maturity Date**
///
/// Latest agreed maturity date on which the principal is to be returned and
/// the interest due (MT320 sequence B).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30P:20090618
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30P {
    /// Maturity date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub maturity_date: NaiveDate,
}

impl SwiftField for Field30P {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let maturity_date = parse_date_yyyymmdd_field(input, "Field 30P maturity date")?;
        Ok(Field30P { maturity_date })
    }

    fn to_swift_string(&self) -> String {
        format!(":30P:{}", format_date_yyyymmdd(&self.maturity_date))
    }
}

/// **Field 30X: Next Interest Due Date**
///
/// Date the next interest is due (MT320 sequence B, rule C3).
///
/// **Format:** `8!n` (Date, YYYYMMDD - T50)
///
/// **Example:**
/// ```text
/// :30X:20090618
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field30X {
    /// Next interest due date (YYYYMMDD)
    #[serde(with = "crate::fields::field32::date_string")]
    #[cfg_attr(feature = "jsonschema", schemars(with = "String"))]
    pub next_interest_due_date: NaiveDate,
}

impl SwiftField for Field30X {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let next_interest_due_date =
            parse_date_yyyymmdd_field(input, "Field 30X next interest due date")?;
        Ok(Field30X {
            next_interest_due_date,
        })
    }

    fn to_swift_string(&self) -> String {
        format!(
            ":30X:{}",
            format_date_yyyymmdd(&self.next_interest_due_date)
        )
    }
}

#[cfg(test)]
mod tests_30_mt300 {
    use super::*;

    #[test]
    fn test_field30tuvf_parse() {
        let field = Field30T::parse("20160405").unwrap();
        assert_eq!(field.trade_date.year(), 2016);
        assert_eq!(field.to_swift_string(), ":30T:20160405");

        let field = Field30U::parse("20170116").unwrap();
        assert_eq!(field.to_swift_string(), ":30U:20170116");

        let field = Field30V::parse("20170118").unwrap();
        assert_eq!(field.to_swift_string(), ":30V:20170118");

        let field = Field30F::parse("20170120").unwrap();
        assert_eq!(field.to_swift_string(), ":30F:20170120");

        let field = Field30P::parse("20090618").unwrap();
        assert_eq!(field.to_swift_string(), ":30P:20090618");

        let field = Field30X::parse("20090618").unwrap();
        assert_eq!(field.to_swift_string(), ":30X:20090618");

        // Invalid dates
        assert!(Field30T::parse("20161305").is_err());
        assert!(Field30T::parse("160405").is_err());
        assert!(Field30T::parse("2016040").is_err());
        assert!(Field30T::parse("2016040a").is_err());
    }
}
