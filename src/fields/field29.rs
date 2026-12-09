use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// **Field 29A: Contact Information**
///
/// Name and/or telephone number of the person the Receiver may contact for
/// queries concerning this transaction.
///
/// **Format:** `4*35x` (Narrative, up to 4 lines)
/// **Codes (between slashes):** DEPT, FAXT, NAME, PHON, TELX
///
/// **Example:**
/// ```text
/// :29A:/NAME/Jones/DEPT/FX Back Office
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field29A {
    /// Contact information lines (max 4 lines, 35 chars each)
    pub narrative: Vec<String>,
}

impl SwiftField for Field29A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        if lines.is_empty() || lines.len() > 4 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 29A allows a maximum of 4 lines, found {}",
                    lines.len()
                ),
            });
        }

        let mut narrative = Vec::with_capacity(lines.len());
        for line in lines {
            if line.len() > 35 {
                return Err(ParseError::InvalidFormat {
                    message: "Field 29A lines must not exceed 35 characters".to_string(),
                });
            }
            narrative.push(line.to_string());
        }

        Ok(Field29A { narrative })
    }

    fn to_swift_string(&self) -> String {
        format!(":29A:{}", self.narrative.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field29a_parse() {
        let field = Field29A::parse("/NAME/Jones/DEPT/FX Back Office").unwrap();
        assert_eq!(field.narrative, vec!["/NAME/Jones/DEPT/FX Back Office"]);

        let field = Field29A::parse("LINE1\nLINE2\nLINE3\nLINE4").unwrap();
        assert_eq!(field.narrative.len(), 4);

        // Max 4 lines
        assert!(Field29A::parse("1\n2\n3\n4\n5").is_err());

        // Line too long
        assert!(Field29A::parse(&"A".repeat(36)).is_err());
    }

    #[test]
    fn test_field29a_to_swift_string() {
        let field = Field29A::parse("/NAME/Jones").unwrap();
        assert_eq!(field.to_swift_string(), ":29A:/NAME/Jones");
    }
}
