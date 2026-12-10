use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// Validate a 1!a indicator against an allowed code list.
fn parse_indicator(input: &str, tag: &str, allowed: &[char]) -> crate::Result<char> {
    if input.len() != 1 {
        return Err(ParseError::InvalidFormat {
            message: format!("Field {} must be a single character (1!a)", tag),
        });
    }
    let c = input.chars().next().unwrap();
    if !allowed.contains(&c) {
        return Err(ParseError::InvalidFormat {
            message: format!(
                "Field {} indicator must be one of: {}",
                tag,
                allowed.iter().collect::<String>()
            ),
        });
    }
    Ok(c)
}

macro_rules! impl_indicator_field {
    ($name:ident, $tag:literal, $allowed:expr, $doc:expr) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
        pub struct $name {
            /// Indicator value
            pub indicator: char,
        }

        impl SwiftField for $name {
            fn parse(input: &str) -> crate::Result<Self>
            where
                Self: Sized,
            {
                let indicator = parse_indicator(input, $tag, $allowed)?;
                Ok($name { indicator })
            }

            fn to_swift_string(&self) -> String {
                format!(":{}:{}", $tag, self.indicator)
            }
        }
    };
}

impl_indicator_field!(
    Field17A,
    "17A",
    &['Y', 'N'],
    "**Field 17A: Buy (Sell) Indicator**\n\nIndicates whether an amount in a split settlement (sequence D)\nis bought or sold.\n\n**Format:** `1!a` - Y (bought) / N (sold)\n\n**Example:**\n```text\n:17A:N\n```"
);
impl_indicator_field!(
    Field17E,
    "17E",
    &['Y', 'N'],
    "**Field 17E: Clearing Threshold Indicator**\n\nSpecifies whether the contract is above or below the clearing\nthreshold (codes: Y/N, T36).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17E:Y\n```"
);
impl_indicator_field!(
    Field17F,
    "17F",
    &['Y', 'N'],
    "**Field 17F: Non-Deliverable Indicator**\n\nSpecifies whether the confirmation is for a non-deliverable or\ncash-settled trade (codes: Y/N, T36; referenced in rules C7/C9).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17F:Y\n```"
);
impl_indicator_field!(
    Field17H,
    "17H",
    &['A', 'P', 'U'],
    "**Field 17H: Allocation Indicator**\n\nSpecifies whether the trade is pre-allocated (P), post-allocated (A)\nor unallocated (U) (codes: A/P/U, T67).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17H:U\n```"
);
impl_indicator_field!(
    Field17I,
    "17I",
    &['Y', 'N'],
    "**Field 17I: Payment versus Payment Settlement Indicator**\n\nSpecifies if the FX transaction is PVP settlement (codes: Y/N, T36).\nMust not be used for trades that settle in CLS.\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17I:Y\n```"
);
impl_indicator_field!(
    Field17L,
    "17L",
    &['Y', 'N'],
    "**Field 17L: Portfolio Compression Indicator**\n\nIndicates if the trade results from portfolio compression\n(codes: Y/N, T36).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17L:N\n```"
);
/// **Field 17M: Corporate Sector Indicator**
///
/// Specifies the corporate sector of the counterparty (e.g. EMIR financial
/// sector codes A/C/F/I/L/O/R/U or NACE section letters A-U).
///
/// **Format:** `1!a` (single uppercase alphabetic character)
///
/// **Example:**
/// ```text
/// :17M:C
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field17M {
    /// Corporate sector indicator (1!a)
    pub indicator: char,
}

impl SwiftField for Field17M {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() != 1 {
            return Err(ParseError::InvalidFormat {
                message: "Field 17M must be a single character (1!a)".to_string(),
            });
        }
        let c = input.chars().next().unwrap();
        if !c.is_ascii_uppercase() {
            return Err(ParseError::InvalidFormat {
                message: "Field 17M indicator must be an uppercase letter (1!a)".to_string(),
            });
        }
        Ok(Field17M { indicator: c })
    }

    fn to_swift_string(&self) -> String {
        format!(":17M:{}", self.indicator)
    }
}
impl_indicator_field!(
    Field17O,
    "17O",
    &['Y', 'N'],
    "**Field 17O: NDF Open Indicator**\n\nDistinguishes an NDF opening (Y) from a valuation/fixing (N)\nconfirmation (codes: Y/N, T36; referenced in rules C7/C8).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17O:Y\n```"
);
impl_indicator_field!(
    Field17P,
    "17P",
    &['F', 'O', 'P', 'U'],
    "**Field 17P: Collateralisation Indicator**\n\nSpecifies whether the transaction is collateralised\n(codes: F fully/O one-way/P partially/U uncollateralised, T67).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17P:U\n```"
);
impl_indicator_field!(
    Field17Q,
    "17Q",
    &['Y', 'N'],
    "**Field 17Q: Trade with Non-EEA Counterparty Indicator**\n\nSpecifies whether the counterparty has entered into a trade with a\nnon-EEA counterparty not subject to reporting (codes: Y/N, T36).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17Q:N\n```"
);
impl_indicator_field!(
    Field17R,
    "17R",
    &['B', 'L'],
    "**Field 17R: Party A's Role**\n\nSpecifies whether party A is the borrower (B) or the lender (L)\n(codes: B/L, T67, MT320 sequence B).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17R:B\n```"
);
impl_indicator_field!(
    Field17S,
    "17S",
    &['Y', 'N'],
    "**Field 17S: Intragroup Trade Indicator**\n\nIndicates if a reported trade falls under the definition of an\nintragroup transaction (codes: Y/N, T36).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17S:N\n```"
);
impl_indicator_field!(
    Field17T,
    "17T",
    &['Y', 'N'],
    "**Field 17T: Block Trade Indicator**\n\nSpecifies whether or not the confirmed deal is a block trade\n(codes: Y/N, T36). Absence means a normal trade.\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17T:N\n```"
);
impl_indicator_field!(
    Field17U,
    "17U",
    &['Y', 'N'],
    "**Field 17U: Split Settlement Indicator**\n\nSpecifies whether the amount is settled as a whole or in several parts\n(codes: Y/N, T36; referenced in rule C3).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17U:Y\n```"
);
impl_indicator_field!(
    Field17W,
    "17W",
    &['Y', 'N'],
    "**Field 17W: Non Standard Flag**\n\nIndicates that the trade has non-standard features (codes: Y/N).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17W:N\n```"
);
impl_indicator_field!(
    Field17X,
    "17X",
    &['Y', 'N'],
    "**Field 17X: Commercial or Treasury Financing Indicator**\n\nSpecifies whether the contract is directly linked to a non-financial\ncounterparty's commercial or treasury financing activity (codes: Y/N, T36).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17X:N\n```"
);
impl_indicator_field!(
    Field17Y,
    "17Y",
    &['F', 'N'],
    "**Field 17Y: Financial Nature of the Counterparty Indicator**\n\nSpecifies the financial nature of the reporting counterparty\n(codes: F financial/N non-financial, T67).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17Y:F\n```"
);
impl_indicator_field!(
    Field17Z,
    "17Z",
    &['Y', 'N'],
    "**Field 17Z: Collateral Portfolio Indicator**\n\nSpecifies if collateral is posted on a portfolio basis\n(codes: Y/N, T36; referenced in rule C6).\n\n**Format:** `1!a`\n\n**Example:**\n```text\n:17Z:N\n```"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yn_indicators() {
        let field = Field17F::parse("Y").unwrap();
        assert_eq!(field.indicator, 'Y');

        let field = Field17U::parse("N").unwrap();
        assert_eq!(field.indicator, 'N');

        // Reject invalid codes
        assert!(Field17F::parse("X").is_err());
        assert!(Field17F::parse("YY").is_err());
        assert!(Field17F::parse("").is_err());

        // 17A/17O/17T/17Z same Y/N pattern
        assert!(Field17A::parse("Y").is_ok());
        assert!(Field17O::parse("N").is_ok());
        assert!(Field17T::parse("Y").is_ok());
        assert!(Field17Z::parse("Y").is_ok());
    }

    #[test]
    fn test_extended_indicators() {
        // 17H: A/P/U
        assert!(Field17H::parse("A").is_ok());
        assert!(Field17H::parse("P").is_ok());
        assert!(Field17H::parse("U").is_ok());
        assert!(Field17H::parse("Y").is_err());

        // 17P: F/O/P/U
        assert!(Field17P::parse("F").is_ok());
        assert!(Field17P::parse("O").is_ok());
        assert!(Field17P::parse("P").is_ok());
        assert!(Field17P::parse("U").is_ok());
        assert!(Field17P::parse("Y").is_err());

        // 17Y: F/N
        assert!(Field17Y::parse("F").is_ok());
        assert!(Field17Y::parse("N").is_ok());
        assert!(Field17Y::parse("Y").is_err());

        // 17R: B/L
        assert_eq!(Field17R::parse("B").unwrap().indicator, 'B');
        assert_eq!(Field17R::parse("L").unwrap().indicator, 'L');
        assert_eq!(Field17R::parse("B").unwrap().to_swift_string(), ":17R:B");
        assert!(Field17R::parse("Y").is_err());

        // 17M: 1!a corporate sector code (EMIR/NACE)
        assert_eq!(Field17M::parse("C").unwrap().indicator, 'C');
        assert_eq!(Field17M::parse("A").unwrap().indicator, 'A');
        assert!(Field17M::parse("1").is_err());
        assert!(Field17M::parse("CC").is_err());
    }

    #[test]
    fn test_to_swift_string() {
        let field = Field17F { indicator: 'Y' };
        assert_eq!(field.to_swift_string(), ":17F:Y");

        let field = Field17U { indicator: 'N' };
        assert_eq!(field.to_swift_string(), ":17U:N");
    }
}
