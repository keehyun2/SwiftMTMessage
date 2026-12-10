use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 83A: Fund or Beneficiary Customer (BIC with Party Identifier)**
///
/// Specifies the fund or beneficiary customer. When the message is sent or
/// received by a fund manager, this field specifies the fund.
///
/// **Format:** `[/1!a][/34x]` + BIC `4!a2!a2!c[3!c]`
///
/// **Example:**
/// ```text
/// :83A:FUNDGB21
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field83A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field83A {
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
        Ok(Field83A {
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
        format!(":83A:{}", result)
    }
}

/// **Field 83a: Fund or Beneficiary Customer** - option variant enum (A or J
/// per MT300). Option J additionally supports the SVBY code (followed by
/// PTYA/PTYB, D26).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field83Party {
    /// Option A: BIC
    #[serde(rename = "83A")]
    A(Field83A),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "83J")]
    J(PartyJIdentification),
}

impl SwiftField for Field83Party {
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
            && let Ok(field) = Field83A::parse(input)
        {
            return Ok(Field83Party::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field83Party::J(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 83a could not be parsed as option A or J".to_string(),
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
            Some("A") => Ok(Field83Party::A(Field83A::parse(value)?)),
            Some("J") => Ok(Field83Party::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 83a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field83Party::A(f) => f.to_swift_string(),
            Field83Party::J(f) => format!(":83J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field83Party::A(_) => Some("A"),
            Field83Party::J(_) => Some("J"),
        }
    }
}

/// **Field 83D: Fund or Instructing Party (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field83D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field83D {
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
                    "Field 83D name and address requires 1 to 4 lines, found {}",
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

        Ok(Field83D {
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
        format!(":83D:{}", result)
    }
}

/// **Field 83a: Fund or Instructing Party** - option variant enum (A, D or J per MT320).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field83PartyADJ {
    /// Option A: BIC
    #[serde(rename = "83A")]
    A(Field83A),
    /// Option D: Name and Address
    #[serde(rename = "83D")]
    D(Field83D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "83J")]
    J(PartyJIdentification),
}

impl SwiftField for Field83PartyADJ {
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
            && let Ok(field) = Field83A::parse(input)
        {
            return Ok(Field83PartyADJ::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field83PartyADJ::J(field));
        }

        if let Ok(field) = Field83D::parse(input) {
            return Ok(Field83PartyADJ::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 83a could not be parsed as option A, D or J".to_string(),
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
            Some("A") => Ok(Field83PartyADJ::A(Field83A::parse(value)?)),
            Some("D") => Ok(Field83PartyADJ::D(Field83D::parse(value)?)),
            Some("J") => Ok(Field83PartyADJ::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 83a (ADJ) does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field83PartyADJ::A(f) => f.to_swift_string(),
            Field83PartyADJ::D(f) => f.to_swift_string(),
            Field83PartyADJ::J(f) => format!(":83J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field83PartyADJ::A(_) => Some("A"),
            Field83PartyADJ::D(_) => Some("D"),
            Field83PartyADJ::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field83_party_variants() {
        // Real-world usage: :83J:/NAME/GI00123
        let field = Field83Party::parse_with_variant("/NAME/GI00123", Some("J"), None).unwrap();
        assert!(matches!(field, Field83Party::J(_)));
        assert_eq!(field.to_swift_string(), ":83J:/NAME/GI00123");

        // SVBY code allowed with PTYA/PTYB
        assert!(Field83Party::parse_with_variant("/SVBY/PTYA", Some("J"), None).is_ok());

        let field = Field83Party::parse_with_variant("FUNDGB21", Some("A"), None).unwrap();
        assert!(matches!(field, Field83Party::A(_)));
    }

    #[test]
    fn test_field83_party_adj_variants() {
        let f_a = Field83PartyADJ::parse_with_variant("FUNDGB21", Some("A"), None).unwrap();
        assert!(matches!(f_a, Field83PartyADJ::A(_)));

        let f_d =
            Field83PartyADJ::parse_with_variant("ALPHA FUND\nLONDON", Some("D"), None).unwrap();
        assert!(matches!(f_d, Field83PartyADJ::D(_)));
        assert_eq!(f_d.to_swift_string(), ":83D:ALPHA FUND\nLONDON");

        let f_j = Field83PartyADJ::parse_with_variant("/NAME/ALPHA FUND", Some("J"), None).unwrap();
        assert!(matches!(f_j, Field83PartyADJ::J(_)));

        // Option D with party identifiers and edge cases
        for input in [
            "/12345678\nALPHA FUND",
            "/C/12345\nALPHA FUND",
            "//CH123456\nALPHA FUND",
        ] {
            let f = Field83PartyADJ::parse_with_variant(input, Some("D"), None).unwrap();
            assert!(matches!(f, Field83PartyADJ::D(_)));
            assert_eq!(f.to_swift_string(), format!(":83D:{}", input));
        }

        assert!(Field83PartyADJ::parse_with_variant("/12345678", Some("D"), None).is_err());
        assert!(Field83PartyADJ::parse_with_variant("1\n2\n3\n4\n5", Some("D"), None).is_err());
        assert!(Field83PartyADJ::parse_with_variant(&"A".repeat(36), Some("D"), None).is_err());
        assert!(Field83PartyADJ::parse_with_variant("FUNDGB21", Some("B"), None).is_err());
    }
}
