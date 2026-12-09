use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 81A: Central Counterparty Clearing House - CCP (BIC)**
///
/// Identifies the central counterparty clearing house of the trade
/// (sequence E).
///
/// **Format:** `[/1!a][/34x]` + BIC
///
/// **Example:**
/// ```text
/// :81A:CCPGUS33
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field81A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field81A {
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
        Ok(Field81A {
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
        format!(":81A:{}", result)
    }
}

/// **Field 81D: Central Counterparty Clearing House - CCP (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x` (Name and Address)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field81D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field81D {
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
                    "Field 81D name and address requires 1 to 4 lines, found {}",
                    name_lines.len()
                ),
            });
        }
        for line in &name_lines {
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 81D name and address lines must not exceed 35 characters"
                        .to_string(),
                });
            }
        }

        Ok(Field81D {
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
        format!(":81D:{}", result)
    }
}

/// **Field 81a: Central Counterparty Clearing House (CCP)** - option variant
/// enum (A, D or J per MT300 sequence E).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field81CCP {
    /// Option A: BIC
    #[serde(rename = "81A")]
    A(Field81A),
    /// Option D: Name and Address
    #[serde(rename = "81D")]
    D(Field81D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "81J")]
    J(PartyJIdentification),
}

impl SwiftField for Field81CCP {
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
            && let Ok(field) = Field81A::parse(input)
        {
            return Ok(Field81CCP::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field81CCP::J(field));
        }

        if let Ok(field) = Field81D::parse(input) {
            return Ok(Field81CCP::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 81a could not be parsed as option A, D or J".to_string(),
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
            Some("A") => Ok(Field81CCP::A(Field81A::parse(value)?)),
            Some("D") => Ok(Field81CCP::D(Field81D::parse(value)?)),
            Some("J") => Ok(Field81CCP::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 81a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field81CCP::A(f) => f.to_swift_string(),
            Field81CCP::D(f) => f.to_swift_string(),
            Field81CCP::J(f) => format!(":81J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field81CCP::A(_) => Some("A"),
            Field81CCP::D(_) => Some("D"),
            Field81CCP::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field81_variants() {
        let field = Field81CCP::parse_with_variant("CCPGUS33", Some("A"), None).unwrap();
        assert!(matches!(field, Field81CCP::A(_)));
        assert_eq!(field.to_swift_string(), ":81A:CCPGUS33");

        let field =
            Field81CCP::parse_with_variant("CCP HOUSE\nMAIN STREET", Some("D"), None).unwrap();
        assert!(matches!(field, Field81CCP::D(_)));
        assert_eq!(field.to_swift_string(), ":81D:CCP HOUSE\nMAIN STREET");

        let field =
            Field81CCP::parse_with_variant("/NAME/CLEARING HOUSE", Some("J"), None).unwrap();
        assert!(matches!(field, Field81CCP::J(_)));
    }
}
