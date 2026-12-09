use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 84A: Dealing Branch Party A (BIC)**
///
/// Specifies the branch of party A with which the deal was done
/// (sequence C).
///
/// **Format:** `[/1!a][/34x]` + BIC
///
/// **Example:**
/// ```text
/// :84A:SAVECHZZXX
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field84A {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// BIC code (8 or 11 chars)
    pub bic: String,
}

impl SwiftField for Field84A {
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
        Ok(Field84A {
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
        format!(":84A:{}", result)
    }
}

/// **Field 84B: Dealing Branch Party A (Party Identifier and Location)**
///
/// **Format:** `[/1!a][/34x]` + `[35x]` (Location)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field84B {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Location (max 35 chars)
    pub location: Option<String>,
}

impl SwiftField for Field84B {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.is_empty() {
            return Ok(Field84B {
                party_identifier: None,
                location: None,
            });
        }

        let lines: Vec<&str> = input.lines().collect();
        if lines.len() > 2 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 84B allows at most 2 lines (party identifier + location), found {}",
                    lines.len()
                ),
            });
        }

        let mut party_identifier = None;
        let mut location = None;

        if lines.len() == 2 {
            let id =
                parse_party_identifier(lines[0])?.ok_or_else(|| ParseError::InvalidFormat {
                    message:
                        "Field 84B first line must be a valid party identifier starting with '/'"
                            .to_string(),
                })?;
            party_identifier = Some(format!("/{}", id));
            if !lines[1].is_empty() {
                location = Some(parse_max_len(lines[1], 35)?);
            }
        } else if lines.len() == 1 && !lines[0].is_empty() {
            if let Some(id) = parse_party_identifier(lines[0])? {
                party_identifier = Some(format!("/{}", id));
            } else {
                location = Some(parse_max_len(lines[0], 35)?);
            }
        }

        Ok(Field84B {
            party_identifier,
            location,
        })
    }

    fn to_swift_string(&self) -> String {
        let mut result = String::new();
        if let Some(ref id) = self.party_identifier {
            result.push_str(id);
            if self.location.is_some() {
                result.push('\n');
            }
        }
        if let Some(ref loc) = self.location {
            result.push_str(loc);
        }
        format!(":84B:{}", result)
    }
}

/// Parse and enforce a maximum length (helper used by option B).
fn parse_max_len(input: &str, max: usize) -> crate::Result<String> {
    if input.len() > max {
        return Err(ParseError::InvalidFormat {
            message: format!("exceeds maximum length of {} characters", max),
        });
    }
    Ok(input.to_string())
}

/// **Field 84D: Dealing Branch Party A (Name and Address)**
///
/// **Format:** `[/1!a][/34x]` + `4*35x` (Name and Address)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field84D {
    /// Optional party identifier (max 34 chars)
    pub party_identifier: Option<String>,
    /// Name and address lines (max 4 lines, 35 chars each)
    pub name_and_address: Vec<String>,
}

impl SwiftField for Field84D {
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
                    "Field 84D name and address requires 1 to 4 lines, found {}",
                    name_lines.len()
                ),
            });
        }
        for line in &name_lines {
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 84D name and address lines must not exceed 35 characters"
                        .to_string(),
                });
            }
        }

        Ok(Field84D {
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
        format!(":84D:{}", result)
    }
}

/// **Field 84a: Dealing Branch Party A** - option variant enum (A, B, D or J
/// per MT300 sequence C). Option J codes may include GBSC, USCH, USFW; ABIC
/// may also be UKWN.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field84DealingBranch {
    /// Option A: BIC
    #[serde(rename = "84A")]
    A(Field84A),
    /// Option B: Party Identifier and Location
    #[serde(rename = "84B")]
    B(Field84B),
    /// Option D: Name and Address
    #[serde(rename = "84D")]
    D(Field84D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "84J")]
    J(PartyJIdentification),
}

impl SwiftField for Field84DealingBranch {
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
            && let Ok(field) = Field84A::parse(input)
        {
            return Ok(Field84DealingBranch::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field84DealingBranch::J(field));
        }

        if let Ok(field) = Field84D::parse(input) {
            return Ok(Field84DealingBranch::D(field));
        }

        if let Ok(field) = Field84B::parse(input) {
            return Ok(Field84DealingBranch::B(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 84a could not be parsed as option A, B, D or J".to_string(),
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
            Some("A") => Ok(Field84DealingBranch::A(Field84A::parse(value)?)),
            Some("B") => Ok(Field84DealingBranch::B(Field84B::parse(value)?)),
            Some("D") => Ok(Field84DealingBranch::D(Field84D::parse(value)?)),
            Some("J") => Ok(Field84DealingBranch::J(PartyJIdentification::parse(value)?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 84a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field84DealingBranch::A(f) => f.to_swift_string(),
            Field84DealingBranch::B(f) => f.to_swift_string(),
            Field84DealingBranch::D(f) => f.to_swift_string(),
            Field84DealingBranch::J(f) => format!(":84J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field84DealingBranch::A(_) => Some("A"),
            Field84DealingBranch::B(_) => Some("B"),
            Field84DealingBranch::D(_) => Some("D"),
            Field84DealingBranch::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field84_variants() {
        let field = Field84DealingBranch::parse_with_variant("SAVECHZZ", Some("A"), None).unwrap();
        assert!(matches!(field, Field84DealingBranch::A(_)));
        assert_eq!(field.to_swift_string(), ":84A:SAVECHZZ");

        let field =
            Field84DealingBranch::parse_with_variant("DEALING BRANCH\nZURICH", Some("D"), None)
                .unwrap();
        assert!(matches!(field, Field84DealingBranch::D(_)));
        assert_eq!(field.to_swift_string(), ":84D:DEALING BRANCH\nZURICH");

        let field = Field84DealingBranch::parse_with_variant("ZURICH MAIN BRANCH", Some("B"), None)
            .unwrap();
        assert!(matches!(field, Field84DealingBranch::B(_)));
        assert_eq!(field.to_swift_string(), ":84B:ZURICH MAIN BRANCH");

        let field =
            Field84DealingBranch::parse_with_variant("/NAME/BRANCH", Some("J"), None).unwrap();
        assert!(matches!(field, Field84DealingBranch::J(_)));
    }
}
