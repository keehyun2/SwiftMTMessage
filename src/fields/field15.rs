use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// Common parser for empty sequence marker fields (15a).
///
/// Sequence markers contain only the field tag, the content is empty.
fn parse_empty(input: &str, tag: &str) -> crate::Result<()> {
    if !input.trim().is_empty() {
        return Err(crate::errors::ParseError::InvalidFormat {
            message: format!("Field {} must be empty (sequence marker only)", tag),
        });
    }
    Ok(())
}

macro_rules! impl_swift_field_empty {
    ($name:ident, $tag:literal, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
        #[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
        pub struct $name {}

        impl SwiftField for $name {
            fn parse(input: &str) -> crate::Result<Self>
            where
                Self: Sized,
            {
                parse_empty(input, $tag)?;
                Ok($name {})
            }

            fn to_swift_string(&self) -> String {
                format!(":{}:", $tag)
            }
        }
    };
}

impl_swift_field_empty!(
    Field15A,
    "15A",
    "**Field 15A: New Sequence (General Information)**\n\nMarks the start of sequence A.\n\n**Format:** Empty field\n**Example:**\n```text\n:15A:\n```"
);
impl_swift_field_empty!(
    Field15B,
    "15B",
    "**Field 15B: New Sequence (Transaction Details)**\n\nMarks the start of sequence B.\n\n**Format:** Empty field\n**Example:**\n```text\n:15B:\n```"
);
impl_swift_field_empty!(
    Field15C,
    "15C",
    "**Field 15C: New Sequence (Optional General Information)**\n\nMarks the start of sequence C.\n\n**Format:** Empty field\n**Example:**\n```text\n:15C:\n```"
);
impl_swift_field_empty!(
    Field15D,
    "15D",
    "**Field 15D: New Sequence (Split Settlement Details)**\n\nMarks the start of sequence D.\n\n**Format:** Empty field\n**Example:**\n```text\n:15D:\n```"
);
impl_swift_field_empty!(
    Field15E,
    "15E",
    "**Field 15E: New Sequence (Reporting Information)**\n\nMarks the start of sequence E.\n\n**Format:** Empty field\n**Example:**\n```text\n:15E:\n```"
);
impl_swift_field_empty!(
    Field15F,
    "15F",
    "**Field 15F: New Sequence (Post-Trade Events)**\n\nMarks the start of sequence F.\n\n**Format:** Empty field\n**Example:**\n```text\n:15F:\n```"
);
impl_swift_field_empty!(
    Field15G,
    "15G",
    "**Field 15G: New Sequence (Tax Information)**\n\nMarks the start of sequence G.\n\n**Format:** Empty field\n**Example:**\n```text\n:15G:\n```"
);
impl_swift_field_empty!(
    Field15H,
    "15H",
    "**Field 15H: New Sequence (Additional Information)**\n\nMarks the start of sequence H.\n\n**Format:** Empty field\n**Example:**\n```text\n:15H:\n```"
);
impl_swift_field_empty!(
    Field15I,
    "15I",
    "**Field 15I: New Sequence (Additional Amounts)**\n\nMarks the start of sequence I.\n\n**Format:** Empty field\n**Example:**\n```text\n:15I:\n```"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field15a_parse() {
        assert!(Field15A::parse("").is_ok());
        assert!(Field15A::parse("\r\n").is_ok());
        assert!(Field15A::parse("SOMETHING").is_err());
    }

    #[test]
    fn test_field15a_to_swift_string() {
        assert_eq!(Field15A {}.to_swift_string(), ":15A:");
        assert_eq!(Field15F {}.to_swift_string(), ":15F:");
        assert_eq!(Field15G {}.to_swift_string(), ":15G:");
        assert_eq!(Field15H {}.to_swift_string(), ":15H:");
        assert_eq!(Field15I {}.to_swift_string(), ":15I:");
        assert!(Field15G::parse("").is_ok());
        assert!(Field15H::parse("").is_ok());
        assert!(Field15I::parse("").is_ok());
    }
}
