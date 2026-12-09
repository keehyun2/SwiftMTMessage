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
}
