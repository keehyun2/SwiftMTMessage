use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 87A: Party B (BIC with Party Identifier)**
///
/// Identifies party B (the receiver when scope is BILA, or the institution or
/// corporate on whose behalf the message is received when scope is AGNT).
///
/// **Format:** `[/1!a][/34x]` + BIC `4!a2!a2!c[3!c]`
///
/// **Example:**
/// ```text
/// :87A:ANYBDEBB
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field87A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field87A {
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
        Ok(Field87A {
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
        format!(":87A:{}", result)
    }
}

/// **Field 87a: Party B** - option variant enum (A or J per MT300).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field87Party {
    /// Option A: BIC
    #[serde(rename = "87A")]
    A(Field87A),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "87J")]
    J(PartyJIdentification),
}

impl SwiftField for Field87Party {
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
            && let Ok(field) = Field87A::parse(input)
        {
            return Ok(Field87Party::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field87Party::J(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 87a could not be parsed as option A or J".to_string(),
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
            Some("A") => Ok(Field87Party::A(Field87A::parse(value)?)),
            Some("J") => Ok(Field87Party::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 87a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field87Party::A(f) => f.to_swift_string(),
            Field87Party::J(f) => format!(":87J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field87Party::A(_) => Some("A"),
            Field87Party::J(_) => Some("J"),
        }
    }
}

/// **Field 87D: Party B (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field87D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field87D {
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
                    "Field 87D name and address requires 1 to 4 lines, found {}",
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

        Ok(Field87D {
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
        format!(":87D:{}", result)
    }
}

/// **Field 87a: Party B** - option variant enum (A, D or J per MT320).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field87PartyADJ {
    /// Option A: BIC
    #[serde(rename = "87A")]
    A(Field87A),
    /// Option D: Name and Address
    #[serde(rename = "87D")]
    D(Field87D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "87J")]
    J(PartyJIdentification),
}

impl SwiftField for Field87PartyADJ {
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
            && let Ok(field) = Field87A::parse(input)
        {
            return Ok(Field87PartyADJ::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field87PartyADJ::J(field));
        }

        if let Ok(field) = Field87D::parse(input) {
            return Ok(Field87PartyADJ::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 87a could not be parsed as option A, D or J".to_string(),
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
            Some("A") => Ok(Field87PartyADJ::A(Field87A::parse(value)?)),
            Some("D") => Ok(Field87PartyADJ::D(Field87D::parse(value)?)),
            Some("J") => Ok(Field87PartyADJ::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 87a (ADJ) does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field87PartyADJ::A(f) => f.to_swift_string(),
            Field87PartyADJ::D(f) => f.to_swift_string(),
            Field87PartyADJ::J(f) => format!(":87J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field87PartyADJ::A(_) => Some("A"),
            Field87PartyADJ::D(_) => Some("D"),
            Field87PartyADJ::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field87a_parse() {
        let field = Field87A::parse("ANYBDEBB").unwrap();
        assert_eq!(field.bic, "ANYBDEBB");
        assert_eq!(field.to_swift_string(), ":87A:ANYBDEBB");
    }

    #[test]
    fn test_field87_party_variants() {
        let field = Field87Party::parse_with_variant("BANAGB2L", Some("A"), None).unwrap();
        assert!(matches!(field, Field87Party::A(_)));

        let field = Field87Party::parse_with_variant("/NAME/BANK B", Some("J"), None).unwrap();
        assert!(matches!(field, Field87Party::J(_)));
        assert_eq!(field.to_swift_string(), ":87J:/NAME/BANK B");
    }

    #[test]
    fn test_field87_party_adj_variants() {
        let f_a = Field87PartyADJ::parse_with_variant("CITICHZZ", Some("A"), None).unwrap();
        assert!(matches!(f_a, Field87PartyADJ::A(_)));

        let f_d = Field87PartyADJ::parse_with_variant("BANK B\nZURICH", Some("D"), None).unwrap();
        assert!(matches!(f_d, Field87PartyADJ::D(_)));
        assert_eq!(f_d.to_swift_string(), ":87D:BANK B\nZURICH");

        let f_j = Field87PartyADJ::parse_with_variant("/NAME/BANK B", Some("J"), None).unwrap();
        assert!(matches!(f_j, Field87PartyADJ::J(_)));

        // Option D with party identifiers and edge cases
        for input in [
            "/12345678\nBANK B",
            "/C/12345\nBANK B",
            "//CH123456\nBANK B",
        ] {
            let f = Field87PartyADJ::parse_with_variant(input, Some("D"), None).unwrap();
            assert!(matches!(f, Field87PartyADJ::D(_)));
            assert_eq!(f.to_swift_string(), format!(":87D:{}", input));
        }

        assert!(Field87PartyADJ::parse_with_variant("/12345678", Some("D"), None).is_err());
        assert!(Field87PartyADJ::parse_with_variant("1\n2\n3\n4\n5", Some("D"), None).is_err());
        assert!(Field87PartyADJ::parse_with_variant(&"A".repeat(36), Some("D"), None).is_err());
        assert!(Field87PartyADJ::parse_with_variant("CITICHZZ", Some("B"), None).is_err());
    }
}
