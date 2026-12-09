use super::field_party_j::PartyJIdentification;
use super::field_utils::parse_party_identifier;
use super::swift_utils::parse_bic;
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// Generate the option A (BIC) and option D (name and address) structs for a
/// party field with the given tags.
macro_rules! party_ad_structs {
    ($a:ident, $d:ident, $tag_a:literal, $tag_d:literal, $name:literal) => {
        #[doc = concat!("**Field ", $name, " (BIC with Party Identifier)**

**Format:** `[/1!a][/34x]` + BIC")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
        pub struct $a {
            /// Optional party identifier (max 34 chars)
            pub party_identifier: Option<String>,
            /// BIC code (8 or 11 chars)
            pub bic: String,
        }

        impl SwiftField for $a {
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
                Ok($a {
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
                format!(concat!(":", $tag_a, ":{}"), result)
            }
        }

        #[doc = concat!("**Field ", $name, " (Name and Address)**

**Format:** `[/1!a][/34x]` + `4*35x`")]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
        pub struct $d {
            /// Optional party identifier (max 34 chars)
            pub party_identifier: Option<String>,
            /// Name and address lines (max 4 lines, 35 chars each)
            pub name_and_address: Vec<String>,
        }

        impl SwiftField for $d {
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
                            concat!(
                                "Field ",
                                $tag_d,
                                " name and address requires 1 to 4 lines, found {}"
                            ),
                            name_lines.len()
                        ),
                    });
                }
                for line in &name_lines {
                    if line.len() > 35 {
                        return Err(ParseError::InvalidFormat {
                            message: "Name and address lines must not exceed 35 characters"
                                .to_string(),
                        });
                    }
                }

                Ok($d {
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
                format!(concat!(":", $tag_d, ":{}"), result)
            }
        }
    };
}

party_ad_structs!(Field91A, Field91D, "91A", "91D", "91A");

/// **Field 91a: Reporting Party** - option variant enum (A, D or J per MT300
/// sequence E, subsequence E1). Identifies the party responsible for
/// regulatory reporting of the trade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub enum Field91ReportingParty {
    /// Option A: BIC
    #[serde(rename = "91A")]
    A(Field91A),
    /// Option D: Name and Address
    #[serde(rename = "91D")]
    D(Field91D),
    /// Option J: Party Identification (5*40x)
    #[serde(rename = "91J")]
    J(PartyJIdentification),
}

impl SwiftField for Field91ReportingParty {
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
            && let Ok(field) = Field91A::parse(input)
        {
            return Ok(Field91ReportingParty::A(field));
        }

        if let Ok(field) = PartyJIdentification::parse(input) {
            return Ok(Field91ReportingParty::J(field));
        }

        if let Ok(field) = Field91D::parse(input) {
            return Ok(Field91ReportingParty::D(field));
        }

        Err(ParseError::InvalidFormat {
            message: "Field 91a could not be parsed as option A, D or J".to_string(),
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
            Some("A") => Ok(Field91ReportingParty::A(Field91A::parse(value)?)),
            Some("D") => Ok(Field91ReportingParty::D(Field91D::parse(value)?)),
            Some("J") => Ok(Field91ReportingParty::J(PartyJIdentification::parse(
                value,
            )?)),
            None => Self::parse(value),
            Some(v) => Err(ParseError::InvalidFormat {
                message: format!("Field 91a does not allow option '{}'", v),
            }),
        }
    }

    fn to_swift_string(&self) -> String {
        match self {
            Field91ReportingParty::A(f) => f.to_swift_string(),
            Field91ReportingParty::D(f) => f.to_swift_string(),
            Field91ReportingParty::J(f) => format!(":91J:{}", f.to_swift_string()),
        }
    }

    fn get_variant_tag(&self) -> Option<&'static str> {
        match self {
            Field91ReportingParty::A(_) => Some("A"),
            Field91ReportingParty::D(_) => Some("D"),
            Field91ReportingParty::J(_) => Some("J"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field91_variants() {
        let field = Field91ReportingParty::parse_with_variant("REPGUS33", Some("A"), None).unwrap();
        assert!(matches!(field, Field91ReportingParty::A(_)));
        assert_eq!(field.to_swift_string(), ":91A:REPGUS33");

        let field =
            Field91ReportingParty::parse_with_variant("REPORTING PARTY\nNEW YORK", Some("D"), None)
                .unwrap();
        assert!(matches!(field, Field91ReportingParty::D(_)));
        assert_eq!(field.to_swift_string(), ":91D:REPORTING PARTY\nNEW YORK");

        let field =
            Field91ReportingParty::parse_with_variant("/NAME/REPORTING PARTY", Some("J"), None)
                .unwrap();
        assert!(matches!(field, Field91ReportingParty::J(_)));
    }
}
