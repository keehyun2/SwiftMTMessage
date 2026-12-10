use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 82A: Party A (BIC with Party Identifier)**
///
/// Identifies party A (the sender when scope is BILA, or the institution or
/// corporate on whose behalf the message is sent when scope is AGNT).
///
/// **Format:** `[/1!a][/34x]` + BIC `4!a2!a2!c[3!c]`
///
/// **Example:**
/// ```text
/// :82A:SAVECHZZ
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field82A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field82A {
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
        Ok(Field82A {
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
        format!(":82A:{}", result)
    }
}

/// **Field 82a: Party A** - option variant enum (A or J per MT300).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field82Party {
    /// Option A: BIC
    #[serde(rename = "82A")]
    A(Field82A),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "82J")]
    J(PartyJIdentification),
}

impl SwiftField for Field82Party {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Prefer option A when the content looks like a BIC
        let lines: Vec<&str> = input.lines().collect();
        let last_line = lines.last().unwrap_or(&"").trim();
        if (8..=11).contains(&last_line.len())
            && last_line
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            && let Ok(field) = Field82A::parse(input)
        {
            return Ok(Field82Party::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field82Party::J(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 82a could not be parsed as option A or J".to_string(),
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
            Some("A") => Ok(Field82Party::A(Field82A::parse(value)?)),
            Some("J") => Ok(Field82Party::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 82a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field82Party::A(f) => f.to_swift_string(),
            Field82Party::J(f) => format!(":82J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field82Party::A(_) => Some("A"),
            Field82Party::J(_) => Some("J"),
        }
    }
}

/// **Field 82D: Party A (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field82D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field82D {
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
                    "Field 82D name and address requires 1 to 4 lines, found {}",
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

        Ok(Field82D {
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
        format!(":82D:{}", result)
    }
}

/// **Field 82a: Party A** - option variant enum (A, D or J per MT320).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field82PartyADJ {
    /// Option A: BIC
    #[serde(rename = "82A")]
    A(Field82A),
    /// Option D: Name and Address
    #[serde(rename = "82D")]
    D(Field82D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "82J")]
    J(PartyJIdentification),
}

impl SwiftField for Field82PartyADJ {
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
            && let Ok(field) = Field82A::parse(input)
        {
            return Ok(Field82PartyADJ::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field82PartyADJ::J(field));
        }

        if let Ok(field) = Field82D::parse(input) {
            return Ok(Field82PartyADJ::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 82a could not be parsed as option A, D or J".to_string(),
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
            Some("A") => Ok(Field82PartyADJ::A(Field82A::parse(value)?)),
            Some("D") => Ok(Field82PartyADJ::D(Field82D::parse(value)?)),
            Some("J") => Ok(Field82PartyADJ::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 82a (ADJ) does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field82PartyADJ::A(f) => f.to_swift_string(),
            Field82PartyADJ::D(f) => f.to_swift_string(),
            Field82PartyADJ::J(f) => format!(":82J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field82PartyADJ::A(_) => Some("A"),
            Field82PartyADJ::D(_) => Some("D"),
            Field82PartyADJ::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field82a_parse() {
        let field = Field82A::parse("SAVECHZZ").unwrap();
        assert_eq!(field.bic, "SAVECHZZ");
        assert!(field.party_identifier.is_none());

        let field = Field82A::parse("/3458245-223\nAGTBUS33").unwrap();
        assert_eq!(field.bic, "AGTBUS33");
        assert!(field.party_identifier.is_some());

        assert!(Field82A::parse("TOOLONGBIC").is_err());
    }

    #[test]
    fn test_field82a_to_swift_string() {
        let field = Field82A::parse("SAVECHZZ").unwrap();
        assert_eq!(field.to_swift_string(), ":82A:SAVECHZZ");

        let field = Field82A::parse("/3458245-223\nAGTBUS33").unwrap();
        assert_eq!(field.to_swift_string(), ":82A:/3458245-223\nAGTBUS33");
    }

    #[test]
    fn test_field82_party_variants() {
        let field = Field82Party::parse_with_variant("SAVECHZZ", Some("A"), None).unwrap();
        assert!(matches!(field, Field82Party::A(_)));

        let field = Field82Party::parse_with_variant("/NAME/BANK A", Some("J"), None).unwrap();
        assert!(matches!(field, Field82Party::J(_)));

        assert_eq!(
            Field82Party::parse_with_variant("SAVECHZZ", Some("A"), None)
                .unwrap()
                .to_swift_string(),
            ":82A:SAVECHZZ"
        );
        assert_eq!(
            Field82Party::parse_with_variant("/NAME/BANK A", Some("J"), None)
                .unwrap()
                .to_swift_string(),
            ":82J:/NAME/BANK A"
        );
    }

    #[test]
    fn test_field82_party_adj_variants() {
        let f_a = Field82PartyADJ::parse_with_variant("BSUIFRPP", Some("A"), None).unwrap();
        assert!(matches!(f_a, Field82PartyADJ::A(_)));
        assert_eq!(f_a.to_swift_string(), ":82A:BSUIFRPP");

        let f_d = Field82PartyADJ::parse_with_variant("BANK A\nPARIS", Some("D"), None).unwrap();
        assert!(matches!(f_d, Field82PartyADJ::D(_)));
        assert_eq!(f_d.to_swift_string(), ":82D:BANK A\nPARIS");

        let f_j = Field82PartyADJ::parse_with_variant("/NAME/BANK A", Some("J"), None).unwrap();
        assert!(matches!(f_j, Field82PartyADJ::J(_)));
        assert_eq!(f_j.to_swift_string(), ":82J:/NAME/BANK A");

        // Option D with party identifiers
        for input in [
            "/12345678\nBANK A",
            "/C/12345\nBANK A",
            "//CH123456\nBANK A",
        ] {
            let f = Field82PartyADJ::parse_with_variant(input, Some("D"), None).unwrap();
            assert!(matches!(f, Field82PartyADJ::D(_)));
            assert_eq!(f.to_swift_string(), format!(":82D:{}", input));
        }

        // Option D edge cases & disallowed option
        assert!(Field82PartyADJ::parse_with_variant("/12345678", Some("D"), None).is_err());
        assert!(Field82PartyADJ::parse_with_variant("1\n2\n3\n4\n5", Some("D"), None).is_err());
        assert!(Field82PartyADJ::parse_with_variant(&"A".repeat(36), Some("D"), None).is_err());
        assert!(Field82PartyADJ::parse_with_variant("BSUIFRPP", Some("B"), None).is_err());
    }
}
