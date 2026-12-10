use super::swift_utils::{parse_max_length, parse_swift_chars};
use crate::errors::ParseError;
use crate::traits::SwiftField;
use serde::{Deserialize, Serialize};

/// Validate a reference field (T26): must not start or end with '/'
/// and must not contain two consecutive slashes '//'.
fn validate_slash_rules(value: &str, field_name: &str) -> Result<(), ParseError> {
    if value.starts_with('/') || value.ends_with('/') {
        return Err(ParseError::InvalidFormat {
            message: format!("{} cannot start or end with '/'", field_name),
        });
    }
    if value.contains("//") {
        return Err(ParseError::InvalidFormat {
            message: format!("{} cannot contain consecutive slashes '//'", field_name),
        });
    }
    Ok(())
}

/// Sort key for T96 comparison: letters take precedence over numbers.
fn t96_key(c: char) -> u32 {
    if c.is_ascii_alphabetic() {
        c as u32
    } else {
        c as u32 + 0x1000
    }
}

/// **Field 22A: Type of Operation**
///
/// Specifies the function of the message.
///
/// **Format:** `4!c` (Type)
/// **Codes:** AMND, CANC, DUPL, EXOP, NEWT (T36)
///
/// **Example:**
/// ```text
/// :22A:NEWT
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22A {
    /// Operation type code
    pub operation_type: String,
}

impl SwiftField for Field22A {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 5] = ["AMND", "CANC", "DUPL", "EXOP", "NEWT"];
        if !CODES.contains(&input) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 22A must be one of AMND, CANC, DUPL, EXOP, NEWT, found '{}'",
                    input
                ),
            });
        }
        Ok(Field22A {
            operation_type: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":22A:{}", self.operation_type)
    }
}

/// **Field 22B: Type of Event**
///
/// Specifies the event in the life of a fixed loan/deposit (MT320 sequence A).
///
/// **Format:** `4!c` (Type)
/// **Codes:** `CONF`, `MATU`, `ROLL` (T93)
///
/// **Example:**
/// ```text
/// :22B:CONF
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22B {
    /// Event type code (CONF, MATU, ROLL)
    pub event_type: String,
}

impl SwiftField for Field22B {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        const CODES: [&str; 3] = ["CONF", "MATU", "ROLL"];
        if !CODES.contains(&input) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 22B must be one of CONF, MATU, ROLL (T93), found '{}'",
                    input
                ),
            });
        }
        Ok(Field22B {
            event_type: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":22B:{}", self.event_type)
    }
}

/// **Field 22C: Common Reference**
///
/// Reference common to both the Sender and the Receiver, made up of the party
/// prefix and suffix of both BICs (without country code) in alphabetical
/// order, separated by a four-digit number derived from field 36.
///
/// **Format:** `4!a2!c4!n4!a2!c` (Party Prefix 1)(Party Suffix 1)(Reference
/// Code)(Party Prefix 2)(Party Suffix 2)
/// **Constraints:** T95 (codes from BIC prefix/suffix), T96 (alphabetical
/// order, letters before numbers), T22 (four-digit number from rate).
///
/// **Example:**
/// ```text
/// :22C:ANYBBB4475SAVEZZ
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22C {
    /// First party code (4!a2!c, e.g. ANYBBB)
    pub party_code_1: String,
    /// Reference code (4!n, derived from field 36 exchange rate)
    pub reference_code: String,
    /// Second party code (4!a2!c, e.g. SAVEZZ)
    pub party_code_2: String,
}

impl Field22C {
    /// Derive the 4-digit reference code (T22) from a field 36 exchange rate:
    /// the rightmost non-zero digit preceded by the three digits to its left,
    /// zero-filled on the left.
    ///
    /// Example: rate 1,4475 -> "4475"; rate 102,18 -> "0218" (wait: rightmost
    /// non-zero of 10218 is 8, preceded by 218 -> "0218").
    pub fn reference_code_from_rate(rate: &str) -> String {
        // Keep only digits of the rate (integer + decimals as printed)
        let digits: Vec<char> = rate.chars().filter(|c| c.is_ascii_digit()).collect();
        let mut rightmost = None;
        for (i, c) in digits.iter().enumerate().rev() {
            if *c != '0' {
                rightmost = Some(i);
                break;
            }
        }
        match rightmost {
            Some(i) => {
                let start = i.saturating_sub(3);
                let mut s: String = digits[start..=i].iter().collect();
                while s.len() < 4 {
                    s.insert(0, '0');
                }
                s
            }
            None => "0000".to_string(),
        }
    }

    /// Verify the T22 rule: reference code equals the code derived from the rate.
    pub fn verify_rate_code(&self, rate: &str) -> bool {
        self.reference_code == Self::reference_code_from_rate(rate)
    }
}

impl SwiftField for Field22C {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        if input.len() != 16 {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 22C must be 4!a2!c4!n4!a2!c (16 characters), found {}",
                    input.len()
                ),
            });
        }

        let party_code_1 = &input[0..6];
        let reference_code = &input[6..10];
        let party_code_2 = &input[10..16];

        // Structure: prefix 4 alpha, suffix 2 alphanumeric, 4 digits
        for (part, name) in [
            (party_code_1, "party code 1"),
            (party_code_2, "party code 2"),
        ] {
            if !part[0..4].chars().all(|c| c.is_ascii_uppercase())
                || !part[4..6]
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            {
                return Err(ParseError::InvalidFormat {
                    message: format!("Field 22C {} must be 4!a2!c", name),
                });
            }
        }
        if !reference_code.chars().all(|c| c.is_ascii_digit()) {
            return Err(ParseError::InvalidFormat {
                message: "Field 22C reference code must be 4!n".to_string(),
            });
        }

        // T96: codes must appear in alphabetical order, letters before numbers
        let key_1: Vec<u32> = party_code_1.chars().map(t96_key).collect();
        let key_2: Vec<u32> = party_code_2.chars().map(t96_key).collect();
        if key_1 > key_2 {
            return Err(ParseError::InvalidFormat {
                message:
                    "Field 22C party codes must be in alphabetical order (letters before numbers)"
                        .to_string(),
            });
        }

        Ok(Field22C {
            party_code_1: party_code_1.to_string(),
            reference_code: reference_code.to_string(),
            party_code_2: party_code_2.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(
            ":22C:{}{}{}",
            self.party_code_1, self.reference_code, self.party_code_2
        )
    }
}

/// **Field 22L: Reporting Jurisdiction**
///
/// Specifies the supervisory party to which the trade needs to be reported.
///
/// **Format:** `35x` (Reporting Jurisdiction)
/// **Codes (may be used):** ASIC, BankOfRussia, CA*, CFTC, ESMA, FCA, FMIA,
/// FSC, HKMA, JFSA, MAS, OTHR, SEC
///
/// **Example:**
/// ```text
/// :22L:CFTC
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22L {
    /// Reporting jurisdiction (max 35 chars)
    pub jurisdiction: String,
}

impl SwiftField for Field22L {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let jurisdiction = parse_max_length(input, 35, "Field 22L jurisdiction")?;
        Ok(Field22L { jurisdiction })
    }

    fn to_swift_string(&self) -> String {
        format!(":22L:{}", self.jurisdiction)
    }
}

/// **Field 22M: UTI Namespace/Issuer Code**
///
/// Unique code identifying the registered entity creating the unique
/// transaction identifier (UTI).
///
/// **Format:** `30x` (Namespace)
///
/// **Example:**
/// ```text
/// :22M:549300MRK1
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22M {
    /// UTI namespace/issuer code (max 30 chars)
    pub namespace: String,
}

impl SwiftField for Field22M {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let namespace = parse_max_length(input, 30, "Field 22M namespace")?;
        Ok(Field22M { namespace })
    }

    fn to_swift_string(&self) -> String {
        format!(":22M:{}", self.namespace)
    }
}

/// **Field 22N: Transaction Identifier**
///
/// In combination with the namespace, the unique transaction identifier (UTI,
/// also called USI) created when the transaction is first executed.
///
/// **Format:** `32x`
///
/// **Example:**
/// ```text
/// :22N:8YCMW4Q668
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22N {
    /// Transaction identifier (max 32 chars)
    pub identifier: String,
}

impl SwiftField for Field22N {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let identifier = parse_max_length(input, 32, "Field 22N identifier")?;
        Ok(Field22N { identifier })
    }

    fn to_swift_string(&self) -> String {
        format!(":22N:{}", self.identifier)
    }
}

/// **Field 22P: PUTI Namespace/Issuer Code**
///
/// Namespace of the entity that created the prior unique transaction
/// identifier (subsequence E1a1).
///
/// **Format:** `30x` (Namespace)
///
/// **Example:**
/// ```text
/// :22P:549300MRK1
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22P {
    /// Prior UTI namespace/issuer code (max 30 chars)
    pub namespace: String,
}

impl SwiftField for Field22P {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let namespace = parse_max_length(input, 30, "Field 22P namespace")?;
        Ok(Field22P { namespace })
    }

    fn to_swift_string(&self) -> String {
        format!(":22P:{}", self.namespace)
    }
}

/// **Field 22R: Prior Transaction Identifier**
///
/// Prior unique transaction identifier (subsequence E1a1, together with 22P).
///
/// **Format:** `32x`
///
/// **Example:**
/// ```text
/// :22R:0Y05MIXR10
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22R {
    /// Prior transaction identifier (max 32 chars)
    pub identifier: String,
}

impl SwiftField for Field22R {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let identifier = parse_max_length(input, 32, "Field 22R identifier")?;
        Ok(Field22R { identifier })
    }

    fn to_swift_string(&self) -> String {
        format!(":22R:{}", self.identifier)
    }
}

/// **Field 22S: Clearing Broker Identification**
///
/// Identification assigned to the clearing broker, distinguishing the CCP leg
/// from the client leg.
///
/// **Format:** `1!a/35x` (Side Indicator)(Identification)
/// **Codes:** C (client leg), P (CCP leg) (T36)
///
/// **Example:**
/// ```text
/// :22S:P/BROKER123
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22S {
    /// Side indicator: C (client) or P (CCP)
    pub side: char,
    /// Clearing broker identification (max 35 chars)
    pub identification: String,
}

impl SwiftField for Field22S {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let (side_str, identification) =
            input
                .split_once('/')
                .ok_or_else(|| ParseError::InvalidFormat {
                    message: "Field 22S must be 1!a/35x (Side Indicator/Identification)"
                        .to_string(),
                })?;

        let side = parse_indicator_side(side_str)?;
        let identification = parse_max_length(identification, 35, "Field 22S identification")?;

        Ok(Field22S {
            side,
            identification,
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":22S:{}/{}", self.side, self.identification)
    }
}

fn parse_indicator_side(side: &str) -> crate::Result<char> {
    if side.len() != 1 || (side != "C" && side != "P") {
        return Err(ParseError::InvalidFormat {
            message: "Field 22S side indicator must be C (client leg) or P (CCP leg)".to_string(),
        });
    }
    Ok(side.chars().next().unwrap())
}

/// **Field 22T: Cleared Product Identification**
///
/// Product identification assigned by the Central Counterparty (CCP).
///
/// **Format:** `35x` (Identification)
///
/// **Example:**
/// ```text
/// :22T:CCPPRODUCT1
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22T {
    /// Cleared product identification (max 35 chars)
    pub identification: String,
}

impl SwiftField for Field22T {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let identification = parse_max_length(input, 35, "Field 22T identification")?;
        Ok(Field22T { identification })
    }

    fn to_swift_string(&self) -> String {
        format!(":22T:{}", self.identification)
    }
}

/// **Field 22U: Underlying Product Identifier**
///
/// Specifies the underlying product type, in line with the ISDA Product
/// Taxonomy.
///
/// **Format:** `6a` (Product Identifier)
/// **Codes:** FXFORW, FXNDFO, FXSPOT, FXSWAP
///
/// **Example:**
/// ```text
/// :22U:FXSPOT
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22U {
    /// Underlying product identifier (6!a)
    pub product: String,
}

impl SwiftField for Field22U {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        // Format: 6a (1 to 6 uppercase alphabetic characters).
        // MRG lists FXFORW, FXNDFO, FXSPOT, FXSWAP as codes that *may* be used (no T36).
        if input.is_empty() || input.len() > 6 || !input.chars().all(|c| c.is_ascii_uppercase()) {
            return Err(ParseError::InvalidFormat {
                message: format!(
                    "Field 22U must be 6a (1 to 6 uppercase letters), found '{}'",
                    input
                ),
            });
        }
        Ok(Field22U {
            product: input.to_string(),
        })
    }

    fn to_swift_string(&self) -> String {
        format!(":22U:{}", self.product)
    }
}

/// **Field 22V: Execution Venue**
///
/// Trading venue of the transaction (BIC, LEI or MIC - ISO 10383).
///
/// **Format:** `35x`
///
/// **Example:**
/// ```text
/// :22V:XNYS
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22V {
    /// Execution venue (max 35 chars)
    pub venue: String,
}

impl SwiftField for Field22V {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let venue = parse_max_length(input, 35, "Field 22V venue")?;
        Ok(Field22V { venue })
    }

    fn to_swift_string(&self) -> String {
        format!(":22V:{}", self.venue)
    }
}

/// **Field 22W: Link Swap Identification**
///
/// Common reference or correlation identification for a swap transaction
/// where the near and far leg are confirmed separately. Only to be used for
/// swap transactions.
///
/// **Format:** `42x` (Identification)
/// **Constraints:** T26 slash rules.
///
/// **Example:**
/// ```text
/// :22W:SWAPLINK123
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22W {
    /// Link swap identification (max 42 chars)
    pub identification: String,
}

impl SwiftField for Field22W {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let identification = parse_max_length(input, 42, "Field 22W identification")?;
        parse_swift_chars(&identification, "Field 22W identification")?;
        validate_slash_rules(&identification, "Field 22W identification")?;
        Ok(Field22W { identification })
    }

    fn to_swift_string(&self) -> String {
        format!(":22W:{}", self.identification)
    }
}

/// **Field 22Q: Collateral Portfolio Code**
///
/// Identifies the portfolio code to which the trade belongs when collateral
/// is posted on a portfolio basis. Required when 17Z is "Y" (rule C6).
///
/// **Format:** `10x` (Portfolio)
///
/// **Example:**
/// ```text
/// :22Q:PORTFOLIO1
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct Field22Q {
    /// Collateral portfolio code (max 10 chars)
    pub portfolio: String,
}

impl SwiftField for Field22Q {
    fn parse(input: &str) -> crate::Result<Self>
    where
        Self: Sized,
    {
        let portfolio = parse_max_length(input, 10, "Field 22Q portfolio")?;
        Ok(Field22Q { portfolio })
    }

    fn to_swift_string(&self) -> String {
        format!(":22Q:{}", self.portfolio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field22a_parse() {
        for code in ["AMND", "CANC", "DUPL", "EXOP", "NEWT"] {
            let field = Field22A::parse(code).unwrap();
            assert_eq!(field.operation_type, code);
        }
        assert!(Field22A::parse("NEWTX").is_err());
        assert!(Field22A::parse("XXXX").is_err());
        assert_eq!(
            Field22A::parse("NEWT").unwrap().to_swift_string(),
            ":22A:NEWT"
        );
    }

    #[test]
    fn test_field22b_parse() {
        for code in ["CONF", "MATU", "ROLL"] {
            let field = Field22B::parse(code).unwrap();
            assert_eq!(field.event_type, code);
            assert_eq!(field.to_swift_string(), format!(":22B:{}", code));
        }
        assert!(Field22B::parse("EXOP").is_err());
        assert!(Field22B::parse("").is_err());
    }

    #[test]
    fn test_field22c_parse_valid() {
        let field = Field22C::parse("ANYBBB4475SAVEZZ").unwrap();
        assert_eq!(field.party_code_1, "ANYBBB");
        assert_eq!(field.reference_code, "4475");
        assert_eq!(field.party_code_2, "SAVEZZ");

        // Codes in alphabetical order
        assert!(Field22C::parse("BANA2L7181BIGCFF").is_ok());
    }

    #[test]
    fn test_field22c_parse_invalid() {
        // Wrong length
        assert!(Field22C::parse("ANYBB4475SAVEZZ").is_err());
        assert!(Field22C::parse("ANYBBB4475SAVEZZZ").is_err());

        // Non-digit reference code
        assert!(Field22C::parse("ANYBBB44X5SAVEZZ").is_err());

        // T96: codes not in alphabetical order
        assert!(Field22C::parse("SAVEZZ4475ANYBBB").is_err());

        // Wrong structure
        assert!(Field22C::parse("ANY1234475SAVEZZ").is_err());
    }

    #[test]
    fn test_field22c_rate_code_derivation() {
        // MRG example: rate 1,4475 -> ANYBBB4475SAVEZZ
        assert_eq!(Field22C::reference_code_from_rate("1,4475"), "4475");

        // Example 22C:GOLD330218IVMA33 with :36:102,18
        assert_eq!(Field22C::reference_code_from_rate("102,18"), "0218");

        // Digits to the left: rightmost non-zero preceded by three
        assert_eq!(Field22C::reference_code_from_rate("0,27181"), "7181");

        // Zero-filled on the left when fewer digits to the left of it
        assert_eq!(Field22C::reference_code_from_rate("2,5"), "0025");

        let field = Field22C::parse("ANYBBB4475SAVEZZ").unwrap();
        assert!(field.verify_rate_code("1,4475"));
        assert!(!field.verify_rate_code("1,4476"));
    }

    #[test]
    fn test_field22s_parse() {
        let field = Field22S::parse("P/BROKER123").unwrap();
        assert_eq!(field.side, 'P');
        assert_eq!(field.identification, "BROKER123");

        assert!(Field22S::parse("C/CLIENT").is_ok());
        assert!(Field22S::parse("X/BROKER").is_err());
        assert!(Field22S::parse("BROKER123").is_err());
    }

    #[test]
    fn test_field22u_parse() {
        assert!(Field22U::parse("FXSPOT").is_ok());
        assert!(Field22U::parse("FXSWAP").is_ok());
        assert!(Field22U::parse("FXFORW").is_ok());
        assert!(Field22U::parse("FXNDFO").is_ok());
        // 6a allows other uppercase alphabetic codes up to 6 chars (MRG: "may be used")
        assert!(Field22U::parse("FXNDF").is_ok());
        assert!(Field22U::parse("IRSWAP").is_ok());
        assert!(Field22U::parse("").is_err());
        assert!(Field22U::parse("TOOLONG").is_err());
        assert!(Field22U::parse("FX1234").is_err());
    }

    #[test]
    fn test_field22w_slash_rules() {
        assert!(Field22W::parse("SWAPLINK123").is_ok());
        assert!(Field22W::parse("/SWAPLINK").is_err());
        assert!(Field22W::parse("SWAPLINK/").is_err());
        assert!(Field22W::parse("SWAP//LINK").is_err());
    }

    #[test]
    fn test_max_length_fields() {
        assert!(Field22L::parse("CFTC").is_ok());
        assert!(Field22L::parse(&"A".repeat(36)).is_err());

        assert!(Field22M::parse(&"A".repeat(31)).is_err());
        assert!(Field22N::parse(&"A".repeat(33)).is_err());
        assert!(Field22P::parse(&"A".repeat(31)).is_err());
        assert!(Field22R::parse(&"A".repeat(33)).is_err());
        assert!(Field22Q::parse(&"A".repeat(11)).is_err());
        assert!(Field22T::parse(&"A".repeat(36)).is_err());
        assert!(Field22V::parse(&"A".repeat(36)).is_err());

        let field = Field22M::parse("549300MRK1").unwrap();
        assert_eq!(field.to_swift_string(), ":22M:549300MRK1");
    }
}
