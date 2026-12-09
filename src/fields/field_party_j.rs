use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// Code list for option J party identification (T78).
pub const PARTY_J_CODES: &[&str] = &[
    "ABIC", // Identifier Code (BIC or UKWN)
    "ACCT", // Account number
    "ADD1", // First line of the address
    "ADD2", // Second line of the address
    "CITY", // City, possibly followed by state and country
    "CLRC", // Clearing code
    "GBSC", // UK domestic sort code (84a/85a only)
    "LEIC", // Legal Entity Identifier
    "NAME", // Party's name
    "NOSI", // Non-standard settlement instruction code (57a)
    "SVBY", // Fund or beneficiary servicing party (83a only)
    "TXID", // Tax identification code
    "USCH", // CHIPS UID (84a/85a only)
    "USFW", // FedWire Routing Number (84a/85a only)
];

/// **Option J Party Identification** (shared by party fields)
///
/// Party identification specified as a list of pairs (Code)(Value), with the
/// codes placed between slashes. Used by option J of fields 53a, 56a, 57a,
/// 58a, 81a, 82a, 83a, 84a, 85a, 87a, 88a, 89a, 91a and 96a.
///
/// **Format:** `5*40x` (Party Identification)
/// **Constraints:** T78 (code/format list), T79 (ABIC must not be the only
/// code present), D26 (SVBY followed by PTYA/PTYB; NOSI followed by CLRD,
/// NDFS, NETS, NONE, SSIS, UKWN).
///
/// **Example:**
/// ```text
/// :82J:/ABIC/BANAUS33XXX/NAME/BANK A
///  WALL STREET, NEW YORK
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct PartyJIdentification {
    /// Party identification lines (max 5 lines, 40 chars each)
    pub lines: Vec<String>,
}

impl PartyJIdentification {
    /// Extract the code tokens present in the identification, e.g. the
    /// identification "/ABIC/BIC/NAME/BANK A" contains codes ABIC and NAME.
    pub fn codes(&self) -> Vec<&'static str> {
        let joined = self.lines.join("\n");
        let mut codes = Vec::new();
        let segments: Vec<&str> = joined.split('/').collect();
        // Segments alternate: value, code, value, code... Codes are single
        // segments (no slash inside) matching the known code list.
        for seg in segments.iter() {
            if let Some(code) = PARTY_J_CODES.iter().find(|c| **c == *seg)
                && !codes.contains(code)
            {
                codes.push(code);
            }
        }
        codes
    }

    /// Return the value that follows a given code, if present.
    pub fn value_for(&self, code: &str) -> Option<String> {
        let joined = self.lines.join("\n");
        let marker = format!("/{}/", code);
        let pos = joined.find(&marker)?;
        let rest = &joined[pos + marker.len()..];
        let end = rest.find('/').unwrap_or(rest.len());
        Some(rest[..end].to_string())
    }
}

impl SwiftField for PartyJIdentification {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let lines: Vec<&str> = input.lines().collect();
        if lines.len() > 5 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Party identification option J allows a maximum of 5 lines, found {}",
                    lines.len()
                ),
            });
        }

        for line in &lines {
            if line.len() > 40 {
                return Err(ParseError::InvalidFormat {
                    message: "Party identification option J lines must not exceed 40 characters"
                        .to_string(),
                });
            }
        }

        let field = PartyJIdentification {
            lines: lines.iter().map(|l| l.to_string()).collect(),
        };

        // T78: validate that all code tokens (segments in code position,
        // i.e. odd segments of the slash-delimited identification) are from
        // the known code list.
        let joined = field.lines.join("\n");
        let segments: Vec<&str> = joined.split('/').collect();
        for (idx, seg) in segments.iter().enumerate() {
            // Codes sit at odd indices: (empty)/(CODE)/(value)/(CODE)/...
            if idx % 2 == 1
                && seg.len() == 4
                && seg
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                && !PARTY_J_CODES.contains(seg)
            {
                return Err(ParseError::InvalidFormat {
                    message: format!(
                        "Unknown code '{}' in option J party identification (T78)",
                        seg
                    ),
                });
            }
        }

        // T78: at least one code pair must be present
        let codes = field.codes();
        if codes.is_empty() {
            return Err(ParseError::InvalidFormat {
                message: "Option J party identification must contain at least one code pair (T78)"
                    .to_string(),
            });
        }

        // T79: ABIC must not be the only code present
        if codes == ["ABIC"] {
            return Err(ParseError::InvalidFormat {
                message: "ABIC must not be the only code present in option J (T79)".to_string(),
            });
        }

        // D26: SVBY must be followed by PTYA or PTYB
        if let Some(value) = field.value_for("SVBY")
            && value != "PTYA"
            && value != "PTYB"
        {
            return Err(ParseError::InvalidFormat {
                message: "SVBY must be followed by PTYA or PTYB (D26)".to_string(),
            });
        }

        // D26: NOSI must be followed by CLRD, NDFS, NETS, NONE, SSIS or UKWN
        if let Some(value) = field.value_for("NOSI") {
            const NOSI_CODES: [&str; 6] = ["CLRD", "NDFS", "NETS", "NONE", "SSIS", "UKWN"];
            if !NOSI_CODES.contains(&value.as_str()) {
                return Err(ParseError::InvalidFormat {
                    message: "NOSI must be followed by CLRD, NDFS, NETS, NONE, SSIS or UKWN (D26)"
                        .to_string(),
                });
            }
        }

        Ok(field)
    }

    fn to_swift_string(&self) -> String {
        self.lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_party_j_parse_valid() {
        let field = PartyJIdentification::parse("/NAME/GI00123").unwrap();
        assert_eq!(field.codes(), vec!["NAME"]);
        assert_eq!(field.value_for("NAME").as_deref(), Some("GI00123"));

        let field =
            PartyJIdentification::parse("/ABIC/BANAUS33XXX/NAME/BANK A\n WALL STREET, NEW YORK")
                .unwrap();
        assert_eq!(field.codes(), vec!["ABIC", "NAME"]);
        assert_eq!(field.value_for("ABIC").as_deref(), Some("BANAUS33XXX"));

        let field = PartyJIdentification::parse("/NOSI/NDFS").unwrap();
        assert_eq!(field.codes(), vec!["NOSI"]);
    }

    #[test]
    fn test_party_j_parse_invalid() {
        // T79: ABIC alone is not allowed
        assert!(PartyJIdentification::parse("/ABIC/BANAUS33XXX").is_err());

        // T78: unknown code
        assert!(PartyJIdentification::parse("/XXXX/BANK").is_err());

        // D26: bad SVBY value
        assert!(PartyJIdentification::parse("/SVBY/PTYC").is_err());
        assert!(PartyJIdentification::parse("/SVBY/PTYA").is_ok());

        // D26: bad NOSI value
        assert!(PartyJIdentification::parse("/NOSI/XXXX").is_err());
        assert!(PartyJIdentification::parse("/NOSI/NONE").is_ok());

        // Max 5 lines
        assert!(PartyJIdentification::parse("1\n2\n3\n4\n5\n6").is_err());

        // Line too long
        assert!(PartyJIdentification::parse(&("/NAME/".to_string() + &"A".repeat(41))).is_err());
    }

    #[test]
    fn test_party_j_to_swift_string() {
        let field = PartyJIdentification::parse("/NAME/GI00123").unwrap();
        assert_eq!(field.to_swift_string(), "/NAME/GI00123");
    }
}
