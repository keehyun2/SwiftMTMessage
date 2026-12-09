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
}
