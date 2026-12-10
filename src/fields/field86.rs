use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::{parse_bic, parse_swift_chars};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 86: Information to Account Owner**
///
/// Additional information to account owner regarding transactions or account activities
/// in statement messages.
///
/// **Format:** `6*65x` (max 6 lines, 65 chars each)
/// **Used in:** MT 940 (customer statement), MT 942 (interim transaction report)
///
/// **Example:**
/// ```text
/// :86:WIRE TRANSFER RECEIVED
/// FROM: INTERNATIONAL BANK
/// PURPOSE: TRADE SETTLEMENT
/// ```

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field86 {
    /// Information narrative for account owner (max 6 lines, 65 chars each)
    pub narrative: Vec<String>,
}

impl SwiftField for Field86 {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let mut lines = Vec::new();

        // Parse up to 6 lines of 65 characters each
        for line in input.lines().take(6) {
            // Validate line length (max 65 characters)
            if line.len() > 65 {
                return Err(ParseError::InvalidFormat {
                    message: format!("Field 86 line exceeds 65 characters: {}", line.len()),
                });
            }

            // Validate SWIFT character set
            parse_swift_chars(line, "Field 86 line")?;

            lines.push(line.to_string());
        }

        if lines.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Field 86 must contain at least one line".to_string(),
            });
        }

        Ok(Field86 { narrative: lines })
    }

    fn to_swift_string(&self) -> String {
        let content = self.narrative.join("\n");
        format!(":86:{}", content)
    }
}

/// **Field 86A: Intermediary 2 (BIC with Party Identifier)**
///
/// Identifies an additional financial institution between the delivery agent
/// and the intermediary (MT320 sequences C/D/E/F/I, rule C7).
///
/// **Format:** `[/1!a][/34x]` + BIC `4!a2!a2!c[3!c]`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field86A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field86A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let mut party_identifier = None;
        let mut bic_part = input.to_string();

        let lines: Vec<&str> = input.lines().collect();
        if let Some(&first) = lines.first()
            && let Some(id) = parse_party_identifier(first)?
        {
            party_identifier = Some(format!("/{}", id));
            bic_part = lines[1..].join("\n");
        }

        let bic = parse_bic(bic_part.trim())?;
        Ok(Field86A {
            party_identifier,
            bic,
        })
    }

    fn to_swift_string(&self) -> String {
        let mut result = String::new();
        if let Some(ref id) = self.party_identifier {
            result.push_str(id);
            result.push('\n');
        }
        result.push_str(&self.bic);
        format!(":86A:{}", result)
    }
}

/// **Field 86D: Intermediary 2 (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field86D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field86D {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let mut party_identifier = None;
        let mut text = input.to_string();

        let lines: Vec<&str> = input.lines().collect();
        if let Some(&first) = lines.first()
            && let Some(id) = parse_party_identifier(first)?
        {
            party_identifier = Some(format!("/{}", id));
            text = lines[1..].join("\n");
        }

        let name_lines: Vec<&str> = text.lines().collect();
        if name_lines.is_empty() || name_lines.len() > 4 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 86D name and address requires 1 to 4 lines, found {}",
                    name_lines.len()
                ),
            });
        }
        for line in &name_lines {
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Name and address lines must not exceed 35 characters".to_string(),
                });
            }
        }

        Ok(Field86D {
            party_identifier,
            name_and_address: name_lines.iter().map(|l| l.to_string()).collect(),
        })
    }

    fn to_swift_string(&self) -> String {
        let mut result = String::new();
        if let Some(ref id) = self.party_identifier {
            result.push_str(id);
            result.push('\n');
        }
        result.push_str(&self.name_and_address.join("\n"));
        format!(":86D:{}", result)
    }
}

/// **Field 86a: Intermediary 2** - option variant enum (A, D or J per MT320).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field86Intermediary2 {
    /// Option A: BIC
    #[serde(rename = "86A")]
    A(Field86A),
    /// Option D: Name and Address
    #[serde(rename = "86D")]
    D(Field86D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "86J")]
    J(PartyJIdentification),
}

impl SwiftField for Field86Intermediary2 {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        let last_line = lines.last().unwrap_or(&"").trim();
        if (8..=11).contains(&last_line.len())
            && last_line
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && let Ok(field) = Field86A::parse(input)
        {
            return Ok(Field86Intermediary2::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field86Intermediary2::J(field));
        }

        if let Ok(field) = Field86D::parse(input) {
            return Ok(Field86Intermediary2::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 86a could not be parsed as option A, D or J".to_string(),
        })
    }

    fn parse_with_variant(
        value: &str,
        variant: Option<&str>,
        _field_tag: Option<&str>,
    ) -> crate::Result<Self>
    where
        Self: Sized,
    {
        match variant {
            Some("A") => Ok(Field86Intermediary2::A(Field86A::parse(value)?)),
            Some("D") => Ok(Field86Intermediary2::D(Field86D::parse(value)?)),
            Some("J") => Ok(Field86Intermediary2::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 86a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field86Intermediary2::A(f) => f.to_swift_string(),
            Field86Intermediary2::D(f) => f.to_swift_string(),
            Field86Intermediary2::J(f) => format!(":86J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field86Intermediary2::A(_) => Some("A"),
            Field86Intermediary2::D(_) => Some("D"),
            Field86Intermediary2::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field86_parse_single_line() {
        let field = Field86::parse("PAYMENT RECEIVED FROM ABC COMPANY FOR INVOICE 12345").unwrap();
        assert_eq!(field.narrative.len(), 1);
        assert_eq!(
            field.narrative[0],
            "PAYMENT RECEIVED FROM ABC COMPANY FOR INVOICE 12345"
        );
    }

    #[test]
    fn test_field86_parse_multiple_lines() {
        let input = "TRANSACTION DETAILS:\nCOUNTERPARTY: ABC CORP\nREFERENCE: PAY-2023-12345\nDESCRIPTION: MONTHLY SERVICE FEE";
        let field = Field86::parse(input).unwrap();
        assert_eq!(field.narrative.len(), 4);
        assert_eq!(field.narrative[0], "TRANSACTION DETAILS:");
        assert_eq!(field.narrative[1], "COUNTERPARTY: ABC CORP");
        assert_eq!(field.narrative[2], "REFERENCE: PAY-2023-12345");
        assert_eq!(field.narrative[3], "DESCRIPTION: MONTHLY SERVICE FEE");
    }

    #[test]
    fn test_field86_line_too_long() {
        let long_line = "THIS LINE IS MUCH TOO LONG TO BE ACCEPTED IN FIELD 86 AS IT EXCEEDS THE 65 CHARACTER LIMIT SIGNIFICANTLY";
        assert!(Field86::parse(long_line).is_err());
    }

    #[test]
    fn test_field86_max_line_length() {
        // Exactly 65 characters should work
        let line_65_chars = "12345678901234567890123456789012345678901234567890123456789012345";
        let field = Field86::parse(line_65_chars).unwrap();
        assert_eq!(field.narrative[0], line_65_chars);
    }

    #[test]
    fn test_field86_max_lines() {
        let input = "LINE 1\nLINE 2\nLINE 3\nLINE 4\nLINE 5\nLINE 6";
        let field = Field86::parse(input).unwrap();
        assert_eq!(field.narrative.len(), 6);
        assert_eq!(field.narrative[0], "LINE 1");
        assert_eq!(field.narrative[5], "LINE 6");
    }

    #[test]
    fn test_field86_empty_input() {
        assert!(Field86::parse("").is_err());
    }

    #[test]
    fn test_field86_to_swift_string() {
        let field = Field86 {
            narrative: vec![
                "WIRE TRANSFER RECEIVED".to_string(),
                "FROM: INTERNATIONAL BANK".to_string(),
                "PURPOSE: TRADE SETTLEMENT".to_string(),
            ],
        };
        let expected =
            ":86:WIRE TRANSFER RECEIVED\nFROM: INTERNATIONAL BANK\nPURPOSE: TRADE SETTLEMENT";
        assert_eq!(field.to_swift_string(), expected);
    }

    #[test]
    fn test_field86_single_line_to_swift_string() {
        let field = Field86 {
            narrative: vec!["DIRECT DEBIT AUTHORIZATION PAYMENT".to_string()],
        };
        assert_eq!(
            field.to_swift_string(),
            ":86:DIRECT DEBIT AUTHORIZATION PAYMENT"
        );
    }

    #[test]
    fn test_field86_account_holder_information() {
        let field = Field86 {
            narrative: vec![
                "ACCOUNT BALANCE UPDATE".to_string(),
                "INTEREST CREDITED: USD 125.50".to_string(),
                "ANNUAL RATE: 2.5%".to_string(),
                "CALCULATION PERIOD: Q4 2023".to_string(),
            ],
        };

        let expected = ":86:ACCOUNT BALANCE UPDATE\nINTEREST CREDITED: USD 125.50\nANNUAL RATE: 2.5%\nCALCULATION PERIOD: Q4 2023";
        assert_eq!(field.to_swift_string(), expected);
        assert_eq!(field.narrative.len(), 4);
    }

    #[test]
    fn test_field86_intermediary2_variants() {
        let f_a = Field86Intermediary2::parse_with_variant("CITIUS33", Some("A"), None).unwrap();
        assert!(matches!(f_a, Field86Intermediary2::A(_)));
        assert_eq!(f_a.to_swift_string(), ":86A:CITIUS33");

        let f_d =
            Field86Intermediary2::parse_with_variant("INTERM BANK 2\nNEW YORK", Some("D"), None)
                .unwrap();
        assert!(matches!(f_d, Field86Intermediary2::D(_)));
        assert_eq!(f_d.to_swift_string(), ":86D:INTERM BANK 2\nNEW YORK");

        let f_j =
            Field86Intermediary2::parse_with_variant("/NAME/INTERM TWO", Some("J"), None).unwrap();
        assert!(matches!(f_j, Field86Intermediary2::J(_)));
        assert_eq!(f_j.to_swift_string(), ":86J:/NAME/INTERM TWO");

        // Option D with party identifiers and edge cases
        for input in [
            "/12345678\nINTERM BANK 2",
            "/C/12345\nINTERM BANK 2",
            "//CH123456\nINTERM BANK 2",
        ] {
            let f = Field86Intermediary2::parse_with_variant(input, Some("D"), None).unwrap();
            assert!(matches!(f, Field86Intermediary2::D(_)));
            assert_eq!(f.to_swift_string(), format!(":86D:{}", input));
        }

        assert!(Field86Intermediary2::parse_with_variant("/12345678", Some("D"), None).is_err());
        assert!(
            Field86Intermediary2::parse_with_variant("1\n2\n3\n4\n5", Some("D"), None).is_err()
        );
        assert!(
            Field86Intermediary2::parse_with_variant(&"A".repeat(36), Some("D"), None).is_err()
        );
        assert!(Field86Intermediary2::parse_with_variant("CITIUS33", Some("B"), None).is_err());
    }
}
