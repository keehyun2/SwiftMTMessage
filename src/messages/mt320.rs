use crate::errors::{ParseError, SwiftValidationError};
use crate::fields::*;
use crate::parser::MessageParser;
use crate::parser::utils::*;
use serde::{Deserialize, Serialize};

/// Shared parser for the settlement agent group (53a, 86a, 56a, 57a, optional 58a)
/// used across sequences C, D, E, and F.
type SettlementAgentsTuple = (
    Option<Field53DeliveryAgentADJ>,
    Option<Field86Intermediary2>,
    Option<Field56IntermediaryADJ>,
    Field57ReceivingAgentADJ,
    Option<Field58BeneficiaryInstitutionADJ>,
);

fn parse_settlement_agents(
    parser: &mut MessageParser,
    with_58: bool,
) -> Result<SettlementAgentsTuple, ParseError> {
    let field_53 = parser.parse_optional_variant_field::<Field53DeliveryAgentADJ>("53")?;
    let field_86 = parser.parse_optional_variant_field::<Field86Intermediary2>("86")?;
    let field_56 = parser.parse_optional_variant_field::<Field56IntermediaryADJ>("56")?;
    let field_57 = parser.parse_variant_field::<Field57ReceivingAgentADJ>("57")?;
    let field_58 = if with_58 {
        parser.parse_optional_variant_field::<Field58BeneficiaryInstitutionADJ>("58")?
    } else {
        None
    };
    Ok((field_53, field_86, field_56, field_57, field_58))
}

fn append_settlement_agents(
    result: &mut String,
    field_53: &Option<Field53DeliveryAgentADJ>,
    field_86: &Option<Field86Intermediary2>,
    field_56: &Option<Field56IntermediaryADJ>,
    field_57: &Field57ReceivingAgentADJ,
    field_58: &Option<Field58BeneficiaryInstitutionADJ>,
) {
    append_optional_field(result, field_53);
    append_optional_field(result, field_86);
    append_optional_field(result, field_56);
    append_field(result, field_57);
    append_optional_field(result, field_58);
}

/// Sequence C - Settlement Instructions for Amounts Payable by Party A (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceC {
    /// New Sequence marker (Field 15C)
    #[serde(rename = "15C", default)]
    pub field_15c: Field15C,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

    /// Intermediary 2 (Field 86a, options A/D/J, conditional - rule C7)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_86: Option<Field86Intermediary2>,

    /// Intermediary (Field 56a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryADJ>,

    /// Receiving Agent (Field 57a, options A/D/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentADJ,

    /// Beneficiary Institution (Field 58a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_58: Option<Field58BeneficiaryInstitutionADJ>,
}

/// Sequence D - Settlement Instructions for Amounts Payable by Party B (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceD {
    /// New Sequence marker (Field 15D)
    #[serde(rename = "15D", default)]
    pub field_15d: Field15D,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

    /// Intermediary 2 (Field 86a, options A/D/J, conditional - rule C7)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_86: Option<Field86Intermediary2>,

    /// Intermediary (Field 56a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryADJ>,

    /// Receiving Agent (Field 57a, options A/D/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentADJ,

    /// Beneficiary Institution (Field 58a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_58: Option<Field58BeneficiaryInstitutionADJ>,
}

/// Sequence E - Settlement Instructions for Interests Payable by Party A (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceE {
    /// New Sequence marker (Field 15E)
    #[serde(rename = "15E", default)]
    pub field_15e: Field15E,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

    /// Intermediary 2 (Field 86a, options A/D/J, conditional - rule C7)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_86: Option<Field86Intermediary2>,

    /// Intermediary (Field 56a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryADJ>,

    /// Receiving Agent (Field 57a, options A/D/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentADJ,

    /// Beneficiary Institution (Field 58a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_58: Option<Field58BeneficiaryInstitutionADJ>,
}

/// Sequence F - Settlement Instructions for Interests Payable by Party B (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceF {
    /// New Sequence marker (Field 15F)
    #[serde(rename = "15F", default)]
    pub field_15f: Field15F,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

    /// Intermediary 2 (Field 86a, options A/D/J, conditional - rule C7)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_86: Option<Field86Intermediary2>,

    /// Intermediary (Field 56a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryADJ>,

    /// Receiving Agent (Field 57a, options A/D/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentADJ,

    /// Beneficiary Institution (Field 58a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_58: Option<Field58BeneficiaryInstitutionADJ>,
}

/// Sequence G - Tax Information (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceG {
    /// New Sequence marker (Field 15G)
    #[serde(rename = "15G", default)]
    pub field_15g: Field15G,

    /// Tax Rate (Field 37L)
    #[serde(rename = "37L")]
    pub field_37l: Field37L,

    /// Transaction Currency and Net Interest Amount (Field 33B)
    #[serde(rename = "33B")]
    pub field_33b: Field33B,

    /// Exchange Rate (Field 36)
    #[serde(rename = "36", skip_serializing_if = "Option::is_none")]
    pub field_36: Option<Field36>,

    /// Reporting Currency and Tax Amount (Field 33E)
    #[serde(rename = "33E", skip_serializing_if = "Option::is_none")]
    pub field_33e: Option<Field33E>,
}

/// Sequence H - Additional Information (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceH {
    /// New Sequence marker (Field 15H)
    #[serde(rename = "15H", default)]
    pub field_15h: Field15H,

    /// Contact Information (Field 29A)
    #[serde(rename = "29A", skip_serializing_if = "Option::is_none")]
    pub field_29a: Option<Field29A>,

    /// Dealing Method (Field 24D)
    #[serde(rename = "24D", skip_serializing_if = "Option::is_none")]
    pub field_24d: Option<Field24D>,

    /// Dealing Branch Party A (Field 84a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_84: Option<Field84DealingBranch>,

    /// Dealing Branch Party B (Field 85a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_85: Option<Field85DealingBranch>,

    /// Broker Identification (Field 88a, conditional - rule C8)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_88: Option<Field88Broker>,

    /// Broker's Commission (Field 71F, conditional - rule C8)
    #[serde(rename = "71F", skip_serializing_if = "Option::is_none")]
    pub field_71f: Option<Field71F>,

    /// Counterparty's Reference (Field 26H)
    #[serde(rename = "26H", skip_serializing_if = "Option::is_none")]
    pub field_26h: Option<Field26H>,

    /// Broker's Reference (Field 21G)
    #[serde(rename = "21G", skip_serializing_if = "Option::is_none")]
    pub field_21g: Option<Field21G>,

    /// Commission and Fees (Field 34C, repetitive)
    #[serde(rename = "34C", default, skip_serializing_if = "Vec::is_empty")]
    pub field_34c: Vec<Field34C>,

    /// Sender to Receiver Information (Field 72)
    #[serde(rename = "72", skip_serializing_if = "Option::is_none")]
    pub field_72: Option<Field72>,
}

/// Repeated payment date & amount entry in Sequence I (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320AdditionalPayment {
    /// Payment Date (Field 30F)
    #[serde(rename = "30F")]
    pub field_30f: Field30F,

    /// Currency, Payment Amount (Field 32H)
    #[serde(rename = "32H")]
    pub field_32h: Field32H,
}

/// Sequence I - Additional Amounts (MT320)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320SequenceI {
    /// New Sequence marker (Field 15I)
    #[serde(rename = "15I", default)]
    pub field_15i: Field15I,

    /// Number of Repetitions (Field 18A) - must equal payments.len() (D96)
    #[serde(rename = "18A")]
    pub field_18a: Field18A,

    /// Repetitive payment date and amount pairs (30F + 32H)
    #[serde(rename = "payments")]
    pub payments: Vec<MT320AdditionalPayment>,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

    /// Intermediary 2 (Field 86a, options A/D/J, conditional - rule C7)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_86: Option<Field86Intermediary2>,

    /// Intermediary (Field 56a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryADJ>,

    /// Receiving Agent (Field 57a, options A/D/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentADJ,
}

/// **MT320: Fixed Loan/Deposit Confirmation**
///
/// Exchanged by or on behalf of the institutions or corporates, party A and
/// party B, which have agreed to a fixed-term loan/deposit transaction.
///
/// **Category:** Category 3 (Treasury Markets - Foreign Exchange, Money Markets
/// and Derivatives)
/// **Specification:** SWIFT Standards MT November 2023 MRG Volume 1
///
/// **Sequences:**
/// - Sequence A: General Information (mandatory)
/// - Sequence B: Transaction Details (mandatory)
/// - Sequence C: Settlement Instructions for Amounts Payable by Party A (mandatory)
/// - Sequence D: Settlement Instructions for Amounts Payable by Party B (mandatory)
/// - Sequence E: Settlement Instructions for Interests Payable by Party A (optional)
/// - Sequence F: Settlement Instructions for Interests Payable by Party B (optional)
/// - Sequence G: Tax Information (optional)
/// - Sequence H: Additional Information (conditional / optional)
/// - Sequence I: Additional Amounts (optional)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT320 {
    // ---------------------------------------------------------------
    // Sequence A - General Information
    // ---------------------------------------------------------------
    /// New Sequence marker (Field 15A)
    #[serde(rename = "15A", default)]
    pub field_15a: Field15A,

    /// Sender's Reference (Field 20)
    #[serde(rename = "20")]
    pub field_20: Field20,

    /// Related Reference (Field 21, conditional - rule C1)
    #[serde(rename = "21", skip_serializing_if = "Option::is_none")]
    pub field_21: Option<Field21NoOption>,

    /// Type of Operation (Field 22A: AMND/CANC/DUPL/NEWT)
    #[serde(rename = "22A")]
    pub field_22a: Field22A,

    /// Scope of Operation (Field 94A: AGNT/BILA/BROK)
    #[serde(rename = "94A", skip_serializing_if = "Option::is_none")]
    pub field_94a: Option<Field94A>,

    /// Type of Event (Field 22B: CONF/MATU/ROLL)
    #[serde(rename = "22B")]
    pub field_22b: Field22B,

    /// Common Reference (Field 22C)
    #[serde(rename = "22C")]
    pub field_22c: Field22C,

    /// Contract Number Party A (Field 21N, conditional - rule C2)
    #[serde(rename = "21N", skip_serializing_if = "Option::is_none")]
    pub field_21n: Option<Field21N>,

    /// Party A (Field 82a, options A/D/J)
    #[serde(flatten)]
    pub field_82: Field82PartyADJ,

    /// Party B (Field 87a, options A/D/J)
    #[serde(flatten)]
    pub field_87: Field87PartyADJ,

    /// Fund or Instructing Party (Field 83a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_83: Option<Field83PartyADJ>,

    /// Terms and Conditions (Field 77D)
    #[serde(rename = "77D", skip_serializing_if = "Option::is_none")]
    pub field_77d: Option<Field77D>,

    // ---------------------------------------------------------------
    // Sequence B - Transaction Details
    // ---------------------------------------------------------------
    /// New Sequence marker (Field 15B)
    #[serde(rename = "15B", default)]
    pub field_15b: Field15B,

    /// Party A's Role (Field 17R: B Borrower / L Lender)
    #[serde(rename = "17R")]
    pub field_17r: Field17R,

    /// Trade Date (Field 30T)
    #[serde(rename = "30T")]
    pub field_30t: Field30T,

    /// Value Date (Field 30V)
    #[serde(rename = "30V")]
    pub field_30v: Field30V,

    /// Maturity Date (Field 30P)
    #[serde(rename = "30P")]
    pub field_30p: Field30P,

    /// Currency and Principal Amount (Field 32B)
    #[serde(rename = "32B")]
    pub field_32b: Field32B,

    /// Amount to be Settled (Field 32H, conditional - rules C3/C4)
    #[serde(rename = "32H", skip_serializing_if = "Option::is_none")]
    pub field_32h: Option<Field32H>,

    /// Next Interest Due Date (Field 30X, conditional - rule C3)
    #[serde(rename = "30X", skip_serializing_if = "Option::is_none")]
    pub field_30x: Option<Field30X>,

    /// Currency and Interest Amount (Field 34E)
    #[serde(rename = "34E")]
    pub field_34e: Field34E,

    /// Interest Rate (Field 37G)
    #[serde(rename = "37G")]
    pub field_37g: Field37G,

    /// Day Count Fraction (Field 14D)
    #[serde(rename = "14D")]
    pub field_14d: Field14D,

    /// Last Day of the First Interest Period (Field 30F, conditional - rules C5/C6)
    #[serde(rename = "30F", skip_serializing_if = "Option::is_none")]
    pub field_30f: Option<Field30F>,

    /// Number of Days (Field 38J, conditional - rule C6)
    #[serde(rename = "38J", skip_serializing_if = "Option::is_none")]
    pub field_38j: Option<Field38J>,

    /// Payment Clearing Centre (Field 39M)
    #[serde(rename = "39M", skip_serializing_if = "Option::is_none")]
    pub field_39m: Option<Field39M>,

    // ---------------------------------------------------------------
    // Settlement & Optional Sequences C - I
    // ---------------------------------------------------------------
    /// Sequence C - Settlement Instructions for Amounts Payable by Party A
    pub sequence_c: MT320SequenceC,

    /// Sequence D - Settlement Instructions for Amounts Payable by Party B
    pub sequence_d: MT320SequenceD,

    /// Sequence E - Settlement Instructions for Interests Payable by Party A
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_e: Option<MT320SequenceE>,

    /// Sequence F - Settlement Instructions for Interests Payable by Party B
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_f: Option<MT320SequenceF>,

    /// Sequence G - Tax Information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_g: Option<MT320SequenceG>,

    /// Sequence H - Additional Information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_h: Option<MT320SequenceH>,

    /// Sequence I - Additional Amounts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_i: Option<MT320SequenceI>,
}

impl MT320 {
    /// Parse MT320 from a raw Block 4 content string
    #[allow(clippy::too_many_lines)]
    pub fn parse_from_block4(block4: &str) -> Result<Self, ParseError> {
        let mut parser = MessageParser::new(block4, "320");

        // -----------------------------------------------------------
        // Sequence A - General Information
        // -----------------------------------------------------------
        let field_15a = parser.parse_field::<Field15A>("15A")?;
        let field_20 = parser.parse_field::<Field20>("20")?;
        let field_21 = parser.parse_optional_field::<Field21NoOption>("21")?;
        let field_22a = parser.parse_field::<Field22A>("22A")?;
        let field_94a = parser.parse_optional_field::<Field94A>("94A")?;
        let field_22b = parser.parse_field::<Field22B>("22B")?;
        let field_22c = parser.parse_field::<Field22C>("22C")?;
        let field_21n = parser.parse_optional_field::<Field21N>("21N")?;
        let field_82 = parser.parse_variant_field::<Field82PartyADJ>("82")?;
        let field_87 = parser.parse_variant_field::<Field87PartyADJ>("87")?;
        let field_83 = parser.parse_optional_variant_field::<Field83PartyADJ>("83")?;
        let field_77d = parser.parse_optional_field::<Field77D>("77D")?;

        // -----------------------------------------------------------
        // Sequence B - Transaction Details
        // -----------------------------------------------------------
        let field_15b = parser.parse_field::<Field15B>("15B")?;
        let field_17r = parser.parse_field::<Field17R>("17R")?;
        let field_30t = parser.parse_field::<Field30T>("30T")?;
        let field_30v = parser.parse_field::<Field30V>("30V")?;
        let field_30p = parser.parse_field::<Field30P>("30P")?;
        let field_32b = parser.parse_field::<Field32B>("32B")?;
        let field_32h = parser.parse_optional_field::<Field32H>("32H")?;
        let field_30x = parser.parse_optional_field::<Field30X>("30X")?;
        let field_34e = parser.parse_field::<Field34E>("34E")?;
        let field_37g = parser.parse_field::<Field37G>("37G")?;
        let field_14d = parser.parse_field::<Field14D>("14D")?;
        let field_30f = parser.parse_optional_field::<Field30F>("30F")?;
        let field_38j = parser.parse_optional_field::<Field38J>("38J")?;
        let field_39m = parser.parse_optional_field::<Field39M>("39M")?;

        // Settlement agent tags (53a/86a/56a/57a/58a), 34C, and 30F/32H repeat across C-I
        parser = parser.with_duplicates(true);

        // -----------------------------------------------------------
        // Sequence C - Settlement Instructions for Amounts Payable by Party A
        // -----------------------------------------------------------
        let field_15c = parser.parse_field::<Field15C>("15C")?;
        let (field_53, field_86, field_56, field_57, field_58) =
            parse_settlement_agents(&mut parser, true)?;
        let sequence_c = MT320SequenceC {
            field_15c,
            field_53,
            field_86,
            field_56,
            field_57,
            field_58,
        };

        // -----------------------------------------------------------
        // Sequence D - Settlement Instructions for Amounts Payable by Party B
        // -----------------------------------------------------------
        let field_15d = parser.parse_field::<Field15D>("15D")?;
        let (field_53, field_86, field_56, field_57, field_58) =
            parse_settlement_agents(&mut parser, true)?;
        let sequence_d = MT320SequenceD {
            field_15d,
            field_53,
            field_86,
            field_56,
            field_57,
            field_58,
        };

        // -----------------------------------------------------------
        // Optional Sequence E - Settlement Instructions for Interests Payable by Party A
        // -----------------------------------------------------------
        let sequence_e = if parser.detect_field("15E") {
            let field_15e = parser.parse_field::<Field15E>("15E")?;
            let (field_53, field_86, field_56, field_57, field_58) =
                parse_settlement_agents(&mut parser, true)?;
            Some(MT320SequenceE {
                field_15e,
                field_53,
                field_86,
                field_56,
                field_57,
                field_58,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence F - Settlement Instructions for Interests Payable by Party B
        // -----------------------------------------------------------
        let sequence_f = if parser.detect_field("15F") {
            let field_15f = parser.parse_field::<Field15F>("15F")?;
            let (field_53, field_86, field_56, field_57, field_58) =
                parse_settlement_agents(&mut parser, true)?;
            Some(MT320SequenceF {
                field_15f,
                field_53,
                field_86,
                field_56,
                field_57,
                field_58,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence G - Tax Information
        // -----------------------------------------------------------
        let sequence_g = if parser.detect_field("15G") {
            let field_15g = parser.parse_field::<Field15G>("15G")?;
            let field_37l = parser.parse_field::<Field37L>("37L")?;
            let field_33b = parser.parse_field::<Field33B>("33B")?;
            let field_36 = parser.parse_optional_field::<Field36>("36")?;
            let field_33e = parser.parse_optional_field::<Field33E>("33E")?;
            Some(MT320SequenceG {
                field_15g,
                field_37l,
                field_33b,
                field_36,
                field_33e,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence H - Additional Information
        // -----------------------------------------------------------
        let sequence_h = if parser.detect_field("15H") {
            let field_15h = parser.parse_field::<Field15H>("15H")?;
            let field_29a = parser.parse_optional_field::<Field29A>("29A")?;
            let field_24d = parser.parse_optional_field::<Field24D>("24D")?;
            let field_84 = parser.parse_optional_variant_field::<Field84DealingBranch>("84")?;
            let field_85 = parser.parse_optional_variant_field::<Field85DealingBranch>("85")?;
            let field_88 = parser.parse_optional_variant_field::<Field88Broker>("88")?;
            let field_71f = parser.parse_optional_field::<Field71F>("71F")?;
            let field_26h = parser.parse_optional_field::<Field26H>("26H")?;
            let field_21g = parser.parse_optional_field::<Field21G>("21G")?;
            let mut field_34c = Vec::new();
            while parser.detect_field("34C") {
                field_34c.push(parser.parse_field::<Field34C>("34C")?);
            }
            let field_72 = parser.parse_optional_field::<Field72>("72")?;
            Some(MT320SequenceH {
                field_15h,
                field_29a,
                field_24d,
                field_84,
                field_85,
                field_88,
                field_71f,
                field_26h,
                field_21g,
                field_34c,
                field_72,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence I - Additional Amounts
        // -----------------------------------------------------------
        let sequence_i = if parser.detect_field("15I") {
            let field_15i = parser.parse_field::<Field15I>("15I")?;
            let field_18a = parser.parse_field::<Field18A>("18A")?;
            let mut payments = Vec::new();
            while parser.detect_field("30F") {
                let pay_30f = parser.parse_field::<Field30F>("30F")?;
                let pay_32h = parser.parse_field::<Field32H>("32H")?;
                payments.push(MT320AdditionalPayment {
                    field_30f: pay_30f,
                    field_32h: pay_32h,
                });
            }
            let (field_53, field_86, field_56, field_57, _) =
                parse_settlement_agents(&mut parser, false)?;
            Some(MT320SequenceI {
                field_15i,
                field_18a,
                payments,
                field_53,
                field_86,
                field_56,
                field_57,
            })
        } else {
            None
        };

        verify_parser_complete(&parser)?;

        Ok(MT320 {
            field_15a,
            field_20,
            field_21,
            field_22a,
            field_94a,
            field_22b,
            field_22c,
            field_21n,
            field_82,
            field_87,
            field_83,
            field_77d,
            field_15b,
            field_17r,
            field_30t,
            field_30v,
            field_30p,
            field_32b,
            field_32h,
            field_30x,
            field_34e,
            field_37g,
            field_14d,
            field_30f,
            field_38j,
            field_39m,
            sequence_c,
            sequence_d,
            sequence_e,
            sequence_f,
            sequence_g,
            sequence_h,
            sequence_i,
        })
    }

    /// C1 (D70): In sequence A, field 21 is optional only when 22B = CONF and
    /// 22A = NEWT; in all other cases field 21 is mandatory.
    fn validate_c1_related_reference(&self) -> Option<SwiftValidationError> {
        let is_conf_newt =
            self.field_22b.event_type == "CONF" && self.field_22a.operation_type == "NEWT";
        if !is_conf_newt && self.field_21.is_none() {
            return Some(SwiftValidationError::business_error(
                "D70",
                "21",
                vec!["22A".to_string(), "22B".to_string()],
                &format!(
                    "Field 21 is mandatory when 22B is {} and 22A is {}",
                    self.field_22b.event_type, self.field_22a.operation_type
                ),
                "In sequence A, field 21 is mandatory unless 22B is CONF and 22A is NEWT (D70)",
            ));
        }
        None
    }

    /// C2 (D72): In sequence A, if field 94A is AGNT, field 21N is mandatory.
    fn validate_c2_contract_number(&self) -> Option<SwiftValidationError> {
        if self.field_94a.as_ref().is_some_and(|f| f.scope == "AGNT") && self.field_21n.is_none() {
            return Some(SwiftValidationError::business_error(
                "D72",
                "21N",
                vec!["94A".to_string()],
                "Field 21N is mandatory when field 94A is AGNT",
                "In sequence A, if field 94A is AGNT, then field 21N is mandatory (D72)",
            ));
        }
        None
    }

    /// C3 (D56): In sequence B, presence of 32H and 30X depends on 22B:
    /// - CONF: 32H not allowed, 30X mandatory
    /// - MATU: 32H mandatory, 30X not allowed
    /// - ROLL: 32H mandatory, 30X mandatory
    fn validate_c3_event_amount_and_interest_date(&self) -> Option<SwiftValidationError> {
        match self.field_22b.event_type.as_str() {
            "CONF" => {
                if self.field_32h.is_some() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "32H",
                        vec!["22B".to_string()],
                        "Field 32H is not allowed when field 22B is CONF",
                        "When 22B is CONF, field 32H in sequence B is not allowed (D56)",
                    ));
                }
                if self.field_30x.is_none() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "30X",
                        vec!["22B".to_string()],
                        "Field 30X is mandatory when field 22B is CONF",
                        "When 22B is CONF, field 30X in sequence B is mandatory (D56)",
                    ));
                }
            }
            "MATU" => {
                if self.field_32h.is_none() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "32H",
                        vec!["22B".to_string()],
                        "Field 32H is mandatory when field 22B is MATU",
                        "When 22B is MATU, field 32H in sequence B is mandatory (D56)",
                    ));
                }
                if self.field_30x.is_some() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "30X",
                        vec!["22B".to_string()],
                        "Field 30X is not allowed when field 22B is MATU",
                        "When 22B is MATU, field 30X in sequence B is not allowed (D56)",
                    ));
                }
            }
            "ROLL" => {
                if self.field_32h.is_none() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "32H",
                        vec!["22B".to_string()],
                        "Field 32H is mandatory when field 22B is ROLL",
                        "When 22B is ROLL, field 32H in sequence B is mandatory (D56)",
                    ));
                }
                if self.field_30x.is_none() {
                    return Some(SwiftValidationError::business_error(
                        "D56",
                        "30X",
                        vec!["22B".to_string()],
                        "Field 30X is mandatory when field 22B is ROLL",
                        "When 22B is ROLL, field 30X in sequence B is mandatory (D56)",
                    ));
                }
            }
            _ => {}
        }
        None
    }

    /// C4 (D57 / T14): When 22B is MATU, field 32H sign depends on 17R:
    /// - 17R = L: negative or zero
    /// - 17R = B: positive or zero
    fn validate_c4_maturity_settlement_sign(&self) -> Option<SwiftValidationError> {
        let f32h = self.field_32h.as_ref()?;
        if f32h.negative && f32h.amount == 0.0 {
            return Some(SwiftValidationError::business_error(
                "T14",
                "32H",
                vec![],
                "Sign N must not be present when field 32H amount is zero",
                "If amount in field 32H is zero, sign N is not allowed (T14)",
            ));
        }
        if self.field_22b.event_type != "MATU" {
            return None;
        }
        match self.field_17r.indicator {
            'L' if !f32h.negative && f32h.amount > 0.0 => {
                Some(SwiftValidationError::business_error(
                    "D57",
                    "32H",
                    vec!["22B".to_string(), "17R".to_string()],
                    "Field 32H must be negative or zero when 22B is MATU and 17R is L",
                    "When 22B is MATU and 17R is L, field 32H must be negative or zero (D57)",
                ))
            }
            'B' if f32h.negative => Some(SwiftValidationError::business_error(
                "D57",
                "32H",
                vec!["22B".to_string(), "17R".to_string()],
                "Field 32H must be positive or zero when 22B is MATU and 17R is B",
                "When 22B is MATU and 17R is B, field 32H must be positive or zero (D57)",
            )),
            _ => None,
        }
    }

    /// C5 (D69): When 22B is MATU, field 30F in sequence B is not allowed.
    fn validate_c5_maturity_no_interest_period_end(&self) -> Option<SwiftValidationError> {
        if self.field_22b.event_type == "MATU" && self.field_30f.is_some() {
            return Some(SwiftValidationError::business_error(
                "D69",
                "30F",
                vec!["22B".to_string()],
                "Field 30F in sequence B is not allowed when 22B is MATU",
                "If field 22B is MATU, field 30F in sequence B is not allowed (D69)",
            ));
        }
        None
    }

    /// C6 (D60): In sequence B, 38J is mandatory iff 30F is present.
    fn validate_c6_number_of_days(&self) -> Option<SwiftValidationError> {
        match (&self.field_30f, &self.field_38j) {
            (Some(_), None) => Some(SwiftValidationError::business_error(
                "D60",
                "38J",
                vec!["30F".to_string()],
                "Field 38J is mandatory when field 30F is present in sequence B",
                "In sequence B, if field 30F is present then field 38J is mandatory (D60)",
            )),
            (None, Some(_)) => Some(SwiftValidationError::business_error(
                "D60",
                "38J",
                vec!["30F".to_string()],
                "Field 38J is not allowed when field 30F is not present in sequence B",
                "In sequence B, if field 30F is not present then field 38J is not allowed (D60)",
            )),
            _ => None,
        }
    }

    /// C7 (E35): In sequences C, D, E (if present), F (if present), and I (if
    /// present), if field 56a is not present then field 86a is not allowed.
    fn validate_c7_intermediary2(&self) -> Option<SwiftValidationError> {
        let pairs: [(&str, bool, bool); 5] = [
            (
                "C",
                self.sequence_c.field_56.is_some(),
                self.sequence_c.field_86.is_some(),
            ),
            (
                "D",
                self.sequence_d.field_56.is_some(),
                self.sequence_d.field_86.is_some(),
            ),
            (
                "E",
                self.sequence_e
                    .as_ref()
                    .is_some_and(|s| s.field_56.is_some()),
                self.sequence_e
                    .as_ref()
                    .is_some_and(|s| s.field_86.is_some()),
            ),
            (
                "F",
                self.sequence_f
                    .as_ref()
                    .is_some_and(|s| s.field_56.is_some()),
                self.sequence_f
                    .as_ref()
                    .is_some_and(|s| s.field_86.is_some()),
            ),
            (
                "I",
                self.sequence_i
                    .as_ref()
                    .is_some_and(|s| s.field_56.is_some()),
                self.sequence_i
                    .as_ref()
                    .is_some_and(|s| s.field_86.is_some()),
            ),
        ];
        for (seq, has_56, has_86) in pairs {
            if !has_56 && has_86 {
                return Some(SwiftValidationError::business_error(
                    "E35",
                    "86a",
                    vec!["56a".to_string()],
                    &format!(
                        "Field 86a in sequence {} is not allowed when field 56a is absent",
                        seq
                    ),
                    "If field 56a is not present in sequence C/D/E/F/I, field 86a is not allowed (E35)",
                ));
            }
        }
        None
    }

    /// C8 (D74): Presence of sequence H and fields 88a/71F depends on 94A:
    /// - BROK: sequence H mandatory, 88a mandatory, 71F optional
    /// - AGNT / BILA / absent: sequence H optional, 88a optional, 71F not allowed
    fn validate_c8_broker_scope(&self) -> Option<SwiftValidationError> {
        let is_brok = self.field_94a.as_ref().is_some_and(|f| f.scope == "BROK");
        if is_brok {
            let Some(ref seq_h) = self.sequence_h else {
                return Some(SwiftValidationError::business_error(
                    "D74",
                    "15H",
                    vec!["94A".to_string()],
                    "Sequence H is mandatory when field 94A is BROK",
                    "When field 94A is BROK, sequence H and field 88a are mandatory (D74)",
                ));
            };
            if seq_h.field_88.is_none() {
                return Some(SwiftValidationError::business_error(
                    "D74",
                    "88a",
                    vec!["94A".to_string()],
                    "Field 88a in sequence H is mandatory when field 94A is BROK",
                    "When field 94A is BROK, field 88a in sequence H is mandatory (D74)",
                ));
            }
        } else if let Some(ref seq_h) = self.sequence_h
            && seq_h.field_71f.is_some()
        {
            return Some(SwiftValidationError::business_error(
                "D74",
                "71F",
                vec!["94A".to_string()],
                "Field 71F in sequence H is only allowed when field 94A is BROK",
                "Field 71F in sequence H is not allowed unless field 94A is BROK (D74)",
            ));
        }
        None
    }

    /// C9 (C02): Currency code in 32B, 32H (seq B), 34E, and 71F (seq H) must match.
    fn validate_c9_currency_match(&self) -> Option<SwiftValidationError> {
        let base_ccy = &self.field_32b.currency;
        if let Some(ref f32h) = self.field_32h
            && &f32h.currency != base_ccy
        {
            return Some(SwiftValidationError::business_error(
                "C02",
                "32H",
                vec!["32B".to_string()],
                &format!(
                    "Field 32H currency {} does not match field 32B currency {}",
                    f32h.currency, base_ccy
                ),
                "The currency code in fields 32B, 32H, 34E and 71F must be the same (C02)",
            ));
        }
        if &self.field_34e.currency != base_ccy {
            return Some(SwiftValidationError::business_error(
                "C02",
                "34E",
                vec!["32B".to_string()],
                &format!(
                    "Field 34E currency {} does not match field 32B currency {}",
                    self.field_34e.currency, base_ccy
                ),
                "The currency code in fields 32B, 32H, 34E and 71F must be the same (C02)",
            ));
        }
        if let Some(ref seq_h) = self.sequence_h
            && let Some(ref f71f) = seq_h.field_71f
            && &f71f.currency != base_ccy
        {
            return Some(SwiftValidationError::business_error(
                "C02",
                "71F",
                vec!["32B".to_string()],
                &format!(
                    "Field 71F currency {} does not match field 32B currency {}",
                    f71f.currency, base_ccy
                ),
                "The currency code in fields 32B, 32H, 34E and 71F must be the same (C02)",
            ));
        }
        None
    }

    /// C10 (C98): In sequence H, if field 15H is present then at least one
    /// other field of sequence H must be present.
    fn validate_c10_sequence_h_content(&self) -> Option<SwiftValidationError> {
        let seq_h = self.sequence_h.as_ref()?;
        let has_content = seq_h.field_29a.is_some()
            || seq_h.field_24d.is_some()
            || seq_h.field_84.is_some()
            || seq_h.field_85.is_some()
            || seq_h.field_88.is_some()
            || seq_h.field_71f.is_some()
            || seq_h.field_26h.is_some()
            || seq_h.field_21g.is_some()
            || !seq_h.field_34c.is_empty()
            || seq_h.field_72.is_some();
        if !has_content {
            return Some(SwiftValidationError::business_error(
                "C98",
                "15H",
                vec![],
                "Sequence H contains no fields after :15H:",
                "In sequence H, if field 15H is present, at least one other field of sequence H must be present (C98)",
            ));
        }
        None
    }

    /// C11 (C32) & D96: Sequence I must contain at least one 30F/32H repetition
    /// and field 18A must equal the number of repetitions.
    fn validate_c11_and_d96_sequence_i(&self) -> Option<SwiftValidationError> {
        let seq_i = self.sequence_i.as_ref()?;
        if seq_i.payments.is_empty() {
            return Some(SwiftValidationError::business_error(
                "C32",
                "30F",
                vec!["15I".to_string()],
                "Sequence I requires at least one 30F/32H additional amount entry",
                "In optional sequence I, mandatory fields (30F, 32H) must be present when the sequence is present (C32)",
            ));
        }
        if seq_i.field_18a.number != seq_i.payments.len() as u32 {
            return Some(SwiftValidationError::business_error(
                "D96",
                "18A",
                vec!["30F".to_string()],
                "Field 18A must equal the number of 30F/32H repetitions in sequence I",
                "Number in field 18A must equal the number of occurrences of field 30F (D96)",
            ));
        }
        None
    }

    /// T36: Field 22A in MT320 only permits AMND, CANC, DUPL, NEWT (EXOP is not valid).
    fn validate_t36_operation_type(&self) -> Option<SwiftValidationError> {
        const ALLOWED: [&str; 4] = ["AMND", "CANC", "DUPL", "NEWT"];
        if !ALLOWED.contains(&self.field_22a.operation_type.as_str()) {
            return Some(SwiftValidationError::business_error(
                "T36",
                "22A",
                vec![],
                &format!(
                    "Field 22A code '{}' is not valid in MT320 (allowed: AMND, CANC, DUPL, NEWT)",
                    self.field_22a.operation_type
                ),
                "Field 22A must be one of AMND, CANC, DUPL, NEWT in MT320 (T36)",
            ));
        }
        None
    }

    /// T22: Field 22C four-digit reference code must match the code derived from
    /// field 37G interest rate.
    fn validate_t22_common_reference_rate(&self) -> Option<SwiftValidationError> {
        let rate_str = format!("{}", self.field_37g.rate).replace('.', ",");
        if !self.field_22c.verify_rate_code(&rate_str) {
            return Some(SwiftValidationError::business_error(
                "T22",
                "22C",
                vec!["37G".to_string()],
                "Field 22C reference code does not match the code derived from field 37G interest rate",
                "The four-digit number in field 22C must consist of the rightmost non-zero digit of field 37G, preceded by the three digits to the left of it (T22)",
            ));
        }
        None
    }

    /// T14: Sign N must not be present when amount/rate in 34E, 37G, or seq I 32H is zero.
    fn validate_t14_zero_signs(&self) -> Option<SwiftValidationError> {
        if self.field_34e.negative && self.field_34e.amount == 0.0 {
            return Some(SwiftValidationError::business_error(
                "T14",
                "34E",
                vec![],
                "Sign N must not be present when field 34E amount is zero",
                "If amount in field 34E is zero, sign N is not allowed (T14)",
            ));
        }
        if self.field_37g.negative && self.field_37g.rate == 0.0 {
            return Some(SwiftValidationError::business_error(
                "T14",
                "37G",
                vec![],
                "Sign N must not be present when field 37G rate is zero",
                "Sign N must not be used when rate in field 37G is equal to 0 (T14)",
            ));
        }
        if let Some(ref seq_i) = self.sequence_i {
            for payment in &seq_i.payments {
                if payment.field_32h.negative && payment.field_32h.amount == 0.0 {
                    return Some(SwiftValidationError::business_error(
                        "T14",
                        "32H",
                        vec![],
                        "Sign N must not be present when sequence I field 32H amount is zero",
                        "If amount in field 32H is zero, sign N is not allowed (T14)",
                    ));
                }
            }
        }
        None
    }

    /// Main validation method - validates all MT320 network rules.
    pub fn validate_network_rules(&self, stop_on_first_error: bool) -> Vec<SwiftValidationError> {
        let mut all_errors = Vec::new();

        let checks: [fn(&MT320) -> Option<SwiftValidationError>; 14] = [
            MT320::validate_c1_related_reference,
            MT320::validate_c2_contract_number,
            MT320::validate_c3_event_amount_and_interest_date,
            MT320::validate_c4_maturity_settlement_sign,
            MT320::validate_c5_maturity_no_interest_period_end,
            MT320::validate_c6_number_of_days,
            MT320::validate_c7_intermediary2,
            MT320::validate_c8_broker_scope,
            MT320::validate_c9_currency_match,
            MT320::validate_c10_sequence_h_content,
            MT320::validate_c11_and_d96_sequence_i,
            MT320::validate_t36_operation_type,
            MT320::validate_t22_common_reference_rate,
            MT320::validate_t14_zero_signs,
        ];

        for check in checks {
            if let Some(error) = check(self) {
                all_errors.push(error);
                if stop_on_first_error {
                    return all_errors;
                }
            }
        }

        all_errors
    }

    /// Check if this is an initial confirmation (22B = CONF)
    pub fn is_confirmation(&self) -> bool {
        self.field_22b.event_type == "CONF"
    }

    /// Check if this is a rollover confirmation (22B = ROLL)
    pub fn is_rollover(&self) -> bool {
        self.field_22b.event_type == "ROLL"
    }

    /// Check if this is a maturity/liquidation confirmation (22B = MATU)
    pub fn is_maturity(&self) -> bool {
        self.field_22b.event_type == "MATU"
    }

    /// Check if this is a brokered confirmation (94A = BROK)
    pub fn is_brokered(&self) -> bool {
        self.field_94a.as_ref().is_some_and(|f| f.scope == "BROK")
    }

    /// Check if Party A is the borrower (17R = B)
    pub fn is_borrower(&self) -> bool {
        self.field_17r.indicator == 'B'
    }

    /// Check if Party A is the lender (17R = L)
    pub fn is_lender(&self) -> bool {
        self.field_17r.indicator == 'L'
    }
}

impl crate::traits::SwiftMessageBody for MT320 {
    fn message_type() -> &'static str {
        "320"
    }

    fn parse_from_block4(block4: &str) -> Result<Self, crate::errors::ParseError> {
        Self::parse_from_block4(block4)
    }

    fn to_mt_string(&self) -> String {
        let mut result = String::new();

        // Sequence A - General Information
        append_field(&mut result, &self.field_15a);
        append_field(&mut result, &self.field_20);
        append_optional_field(&mut result, &self.field_21);
        append_field(&mut result, &self.field_22a);
        append_optional_field(&mut result, &self.field_94a);
        append_field(&mut result, &self.field_22b);
        append_field(&mut result, &self.field_22c);
        append_optional_field(&mut result, &self.field_21n);
        append_field(&mut result, &self.field_82);
        append_field(&mut result, &self.field_87);
        append_optional_field(&mut result, &self.field_83);
        append_optional_field(&mut result, &self.field_77d);

        // Sequence B - Transaction Details
        append_field(&mut result, &self.field_15b);
        append_field(&mut result, &self.field_17r);
        append_field(&mut result, &self.field_30t);
        append_field(&mut result, &self.field_30v);
        append_field(&mut result, &self.field_30p);
        append_field(&mut result, &self.field_32b);
        append_optional_field(&mut result, &self.field_32h);
        append_optional_field(&mut result, &self.field_30x);
        append_field(&mut result, &self.field_34e);
        append_field(&mut result, &self.field_37g);
        append_field(&mut result, &self.field_14d);
        append_optional_field(&mut result, &self.field_30f);
        append_optional_field(&mut result, &self.field_38j);
        append_optional_field(&mut result, &self.field_39m);

        // Sequence C
        append_field(&mut result, &self.sequence_c.field_15c);
        append_settlement_agents(
            &mut result,
            &self.sequence_c.field_53,
            &self.sequence_c.field_86,
            &self.sequence_c.field_56,
            &self.sequence_c.field_57,
            &self.sequence_c.field_58,
        );

        // Sequence D
        append_field(&mut result, &self.sequence_d.field_15d);
        append_settlement_agents(
            &mut result,
            &self.sequence_d.field_53,
            &self.sequence_d.field_86,
            &self.sequence_d.field_56,
            &self.sequence_d.field_57,
            &self.sequence_d.field_58,
        );

        // Sequence E
        if let Some(ref seq_e) = self.sequence_e {
            append_field(&mut result, &seq_e.field_15e);
            append_settlement_agents(
                &mut result,
                &seq_e.field_53,
                &seq_e.field_86,
                &seq_e.field_56,
                &seq_e.field_57,
                &seq_e.field_58,
            );
        }

        // Sequence F
        if let Some(ref seq_f) = self.sequence_f {
            append_field(&mut result, &seq_f.field_15f);
            append_settlement_agents(
                &mut result,
                &seq_f.field_53,
                &seq_f.field_86,
                &seq_f.field_56,
                &seq_f.field_57,
                &seq_f.field_58,
            );
        }

        // Sequence G
        if let Some(ref seq_g) = self.sequence_g {
            append_field(&mut result, &seq_g.field_15g);
            append_field(&mut result, &seq_g.field_37l);
            append_field(&mut result, &seq_g.field_33b);
            append_optional_field(&mut result, &seq_g.field_36);
            append_optional_field(&mut result, &seq_g.field_33e);
        }

        // Sequence H
        if let Some(ref seq_h) = self.sequence_h {
            append_field(&mut result, &seq_h.field_15h);
            append_optional_field(&mut result, &seq_h.field_29a);
            append_optional_field(&mut result, &seq_h.field_24d);
            append_optional_field(&mut result, &seq_h.field_84);
            append_optional_field(&mut result, &seq_h.field_85);
            append_optional_field(&mut result, &seq_h.field_88);
            append_optional_field(&mut result, &seq_h.field_71f);
            append_optional_field(&mut result, &seq_h.field_26h);
            append_optional_field(&mut result, &seq_h.field_21g);
            for commission in &seq_h.field_34c {
                append_field(&mut result, commission);
            }
            append_optional_field(&mut result, &seq_h.field_72);
        }

        // Sequence I
        if let Some(ref seq_i) = self.sequence_i {
            append_field(&mut result, &seq_i.field_15i);
            append_field(&mut result, &seq_i.field_18a);
            for payment in &seq_i.payments {
                append_field(&mut result, &payment.field_30f);
                append_field(&mut result, &payment.field_32h);
            }
            append_settlement_agents(
                &mut result,
                &seq_i.field_53,
                &seq_i.field_86,
                &seq_i.field_56,
                &seq_i.field_57,
                &None,
            );
        }

        finalize_mt_string(result, false)
    }

    fn validate_network_rules(&self, stop_on_first_error: bool) -> Vec<SwiftValidationError> {
        self.validate_network_rules(stop_on_first_error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SwiftParser;
    use crate::traits::SwiftMessageBody;

    // MRG Example 1, Message 1: New Confirmation (Borrower)
    const EXAMPLE_1_CONF_BORROWER: &str = "\
:15A:\r\n\
:20:LD000618\r\n\
:22A:NEWT\r\n\
:22B:CONF\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:BSUIFRPP\r\n\
:87A:CITICHZZ\r\n\
:15B:\r\n\
:17R:B\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20090618\r\n\
:32B:CHF5000000,\r\n\
:30X:20090618\r\n\
:34E:CHF210000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ\r\n\
:15D:\r\n\
:57A:BSUICH22";

    // MRG Example 1, Message 2: New Confirmation (Lender)
    const EXAMPLE_1_CONF_LENDER: &str = "\
:15A:\r\n\
:20:TR832688\r\n\
:22A:NEWT\r\n\
:22B:CONF\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:CITICHZZ\r\n\
:87A:BSUIFRPP\r\n\
:15B:\r\n\
:17R:L\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20090618\r\n\
:32B:CHF5000000,\r\n\
:30X:20090618\r\n\
:34E:NCHF210000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:57A:BSUICH22\r\n\
:15D:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ";

    // MRG Example 2, Message 1: Renewal/Rollover Confirmation (Borrower)
    const EXAMPLE_2_ROLL_BORROWER: &str = "\
:15A:\r\n\
:20:LD010618\r\n\
:21:LD000618\r\n\
:22A:NEWT\r\n\
:22B:ROLL\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:BSUIFRPP\r\n\
:87A:CITICHZZ\r\n\
:15B:\r\n\
:17R:B\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20081218\r\n\
:32B:CHF4000000,\r\n\
:32H:CHF1000000,\r\n\
:30X:20081218\r\n\
:34E:CHF84000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ\r\n\
:15D:\r\n\
:57A:BSUICH22";

    // MRG Example 2, Message 2: Renewal/Rollover Confirmation (Lender)
    const EXAMPLE_2_ROLL_LENDER: &str = "\
:15A:\r\n\
:20:TR847341\r\n\
:21:TR832688\r\n\
:22A:NEWT\r\n\
:22B:ROLL\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:CITICHZZ\r\n\
:87A:BSUIFRPP\r\n\
:15B:\r\n\
:17R:L\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20081218\r\n\
:32B:CHF4000000,\r\n\
:32H:NCHF1000000,\r\n\
:30X:20081218\r\n\
:34E:NCHF84000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:57A:BSUICH22\r\n\
:15D:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ";

    // MRG Example 3, Message 1: Liquidation/Maturity Notice (Borrower)
    const EXAMPLE_3_MATU_BORROWER: &str = "\
:15A:\r\n\
:20:LD011218\r\n\
:21:LD010618\r\n\
:22A:NEWT\r\n\
:22B:MATU\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:BSUIFRPP\r\n\
:87A:CITICHZZ\r\n\
:15B:\r\n\
:17R:B\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20081218\r\n\
:32B:CHF4000000,\r\n\
:32H:CHF4084000,\r\n\
:34E:CHF84000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ\r\n\
:15D:\r\n\
:57A:BSUICH22";

    // MRG Example 3, Message 2: Liquidation/Maturity Notice (Lender)
    const EXAMPLE_3_MATU_LENDER: &str = "\
:15A:\r\n\
:20:TR858265\r\n\
:21:TR847341\r\n\
:22A:NEWT\r\n\
:22B:MATU\r\n\
:22C:BSUIPP0042CITIZZ\r\n\
:82A:CITICHZZ\r\n\
:87A:BSUIFRPP\r\n\
:15B:\r\n\
:17R:L\r\n\
:30T:20080613\r\n\
:30V:20080618\r\n\
:30P:20081218\r\n\
:32B:CHF4000000,\r\n\
:32H:NCHF4084000,\r\n\
:34E:NCHF84000,\r\n\
:37G:4,2\r\n\
:14D:360/360\r\n\
:15C:\r\n\
:57A:BSUICH22\r\n\
:15D:\r\n\
:53A:BSUICH22\r\n\
:57A:CITICHZZ";

    #[test]
    fn test_parse_all_mrg_examples() {
        for (name, raw) in [
            ("Example 1 CONF Borrower", EXAMPLE_1_CONF_BORROWER),
            ("Example 1 CONF Lender", EXAMPLE_1_CONF_LENDER),
            ("Example 2 ROLL Borrower", EXAMPLE_2_ROLL_BORROWER),
            ("Example 2 ROLL Lender", EXAMPLE_2_ROLL_LENDER),
            ("Example 3 MATU Borrower", EXAMPLE_3_MATU_BORROWER),
            ("Example 3 MATU Lender", EXAMPLE_3_MATU_LENDER),
        ] {
            let msg = MT320::parse_from_block4(raw)
                .unwrap_or_else(|e| panic!("{} failed to parse: {}", name, e));
            let errors = msg.validate_network_rules(false);
            assert!(
                errors.is_empty(),
                "{} failed network rules: {:?}",
                name,
                errors
            );
            let mt_str = msg.to_mt_string();
            let reparsed = MT320::parse_from_block4(&mt_str)
                .unwrap_or_else(|e| panic!("{} reparse failed: {}", name, e));
            assert_eq!(msg, reparsed, "{} round-trip mismatch", name);

            let json = serde_json::to_string(&msg).unwrap();
            let from_json: MT320 = serde_json::from_str(&json).unwrap();
            assert_eq!(msg, from_json, "{} JSON round-trip mismatch", name);
        }
    }

    #[test]
    fn test_example_helpers_and_fields() {
        let conf = MT320::parse_from_block4(EXAMPLE_1_CONF_BORROWER).unwrap();
        assert!(conf.is_confirmation());
        assert!(!conf.is_rollover());
        assert!(!conf.is_maturity());
        assert!(conf.is_borrower());
        assert!(!conf.is_lender());
        assert!(!conf.is_brokered());
        assert_eq!(conf.field_32b.currency, "CHF");
        assert_eq!(conf.field_32b.amount, 5_000_000.0);
        assert_eq!(conf.field_37g.rate, 4.2);

        let matu_l = MT320::parse_from_block4(EXAMPLE_3_MATU_LENDER).unwrap();
        assert!(matu_l.is_maturity());
        assert!(matu_l.is_lender());
        assert!(matu_l.field_32h.as_ref().unwrap().negative);
        assert!(matu_l.field_34e.negative);
    }

    #[test]
    fn test_parse_auto_full_mt320_message() {
        let full = format!(
            "{{1:F01BSUIFRPPXXXX0001000001}}{{2:I320CITICHZZXXXXN}}{{4:\r\n{}\r\n-}}",
            EXAMPLE_1_CONF_BORROWER
        );
        let parsed = SwiftParser::parse_auto(&full).unwrap();
        assert_eq!(parsed.message_type(), "320");
        let mt320 = parsed.as_mt320().unwrap();
        assert_eq!(mt320.fields.field_20.reference, "LD000618");
    }

    #[test]
    fn test_mega_mt320_all_sequences_a_to_i() {
        let mega = "\
:15A:\r\n\
:20:MEGA320REF01\r\n\
:21:PRIORREF01\r\n\
:22A:NEWT\r\n\
:94A:BROK\r\n\
:22B:ROLL\r\n\
:22C:ANYBBB0375SAVEZZ\r\n\
:21N:CONT-998877\r\n\
:82D:PARTY A CORP\r\n\
PARIS\r\n\
:87J:/NAME/PARTY B BANK\r\n\
:83A:FUNDGB21\r\n\
:77D:/WITH/\r\n\
WITHHOLDING TAX APPLIES\r\n\
:15B:\r\n\
:17R:B\r\n\
:30T:20230613\r\n\
:30V:20230618\r\n\
:30P:20240618\r\n\
:32B:EUR10000000,00\r\n\
:32H:EUR500000,00\r\n\
:30X:20230918\r\n\
:34E:EUR93750,00\r\n\
:37G:3,75\r\n\
:14D:ACT/360\r\n\
:30F:20230918\r\n\
:38J:M003\r\n\
:39M:GB\r\n\
:15C:\r\n\
:53A:BSUICH22\r\n\
:86A:DEUTDEFF\r\n\
:56D:INTERM BANK\r\n\
FRANKFURT\r\n\
:57A:CITICHZZ\r\n\
:58J:/NAME/BENEFICIARY A\r\n\
:15D:\r\n\
:53J:/NAME/DELIVERY B\r\n\
:86D:INTERM 2 B\r\n\
ZURICH\r\n\
:56A:UBSWCHZH\r\n\
:57D:RECEIVING B\r\n\
PARIS\r\n\
:58A:BSUIFRPP\r\n\
:15E:\r\n\
:53A:BSUICH22\r\n\
:86J:/NAME/INT2 E\r\n\
:56A:DEUTDEFF\r\n\
:57A:CITICHZZ\r\n\
:58A:CITICHZZ\r\n\
:15F:\r\n\
:53A:CITICHZZ\r\n\
:56A:UBSWCHZH\r\n\
:57A:BSUICH22\r\n\
:15G:\r\n\
:37L:15,5\r\n\
:33B:EUR79218,75\r\n\
:36:1,085\r\n\
:33E:USD15766,40\r\n\
:15H:\r\n\
:29A:DESK PHONE +33123456789\r\n\
:24D:BROK/VOICE\r\n\
:84A:BSUIFRPP\r\n\
:85B:/123456\r\n\
ZURICH DESK\r\n\
:88A:HBUTHKHH\r\n\
:71F:EUR1250,00\r\n\
:26H:CPTYREF-123\r\n\
:21G:BRKREF-456\r\n\
:34C:CHAR/EUR250,00\r\n\
:34C:EXEC/PCT0,025\r\n\
:72:/TIME/1430\r\n\
:15I:\r\n\
:18A:2\r\n\
:30F:20230618\r\n\
:32H:EUR5000,00\r\n\
:30F:20231218\r\n\
:32H:NEUR2500,00\r\n\
:53A:BSUICH22\r\n\
:86A:DEUTDEFF\r\n\
:56A:UBSWCHZH\r\n\
:57A:CITICHZZ";

        let parsed = MT320::parse_from_block4(mega).unwrap();
        let errors = parsed.validate_network_rules(false);
        assert!(
            errors.is_empty(),
            "Unexpected validation errors: {:?}",
            errors
        );
        assert!(parsed.is_brokered());
        assert!(parsed.sequence_e.is_some());
        assert!(parsed.sequence_f.is_some());
        assert!(parsed.sequence_g.is_some());
        assert_eq!(parsed.sequence_h.as_ref().unwrap().field_34c.len(), 2);
        assert_eq!(parsed.sequence_i.as_ref().unwrap().payments.len(), 2);

        let serialized = parsed.to_mt_string();
        let reparsed = MT320::parse_from_block4(&serialized).unwrap();
        assert_eq!(parsed, reparsed);

        let json = serde_json::to_string(&parsed).unwrap();
        let from_json: MT320 = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, from_json);
    }

    #[test]
    fn test_rule_c1_d70_related_reference() {
        // AMND with CONF requires field 21
        let missing_21 = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:AMND");
        let msg = MT320::parse_from_block4(&missing_21).unwrap();
        let errs = msg.validate_network_rules(false);
        assert!(errs.iter().any(|e| e.error_code() == "D70"));

        // ROLL requires field 21
        let roll_no_21 = EXAMPLE_2_ROLL_BORROWER.replace(":21:LD000618\r\n", "");
        let msg = MT320::parse_from_block4(&roll_no_21).unwrap();
        let errs = msg.validate_network_rules(false);
        assert!(errs.iter().any(|e| e.error_code() == "D70"));
    }

    #[test]
    fn test_rule_c2_d72_agnt_requires_21n() {
        let agnt_no_21n = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:NEWT\r\n:94A:AGNT");
        let msg = MT320::parse_from_block4(&agnt_no_21n).unwrap();
        let errs = msg.validate_network_rules(false);
        assert!(errs.iter().any(|e| e.error_code() == "D72"));

        let agnt_with_21n = agnt_no_21n.replace(
            ":22C:BSUIPP0042CITIZZ",
            ":22C:BSUIPP0042CITIZZ\r\n:21N:CON123",
        );
        let msg = MT320::parse_from_block4(&agnt_with_21n).unwrap();
        assert!(msg.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_rule_c3_d56_conf_matu_roll() {
        // CONF with 32H -> D56
        let conf_with_32h =
            EXAMPLE_1_CONF_BORROWER.replace(":32B:CHF5000000,", ":32B:CHF5000000,\r\n:32H:CHF100,");
        let msg = MT320::parse_from_block4(&conf_with_32h).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );

        // CONF without 30X -> D56
        let conf_no_30x = EXAMPLE_1_CONF_BORROWER.replace(":30X:20090618\r\n", "");
        let msg = MT320::parse_from_block4(&conf_no_30x).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );

        // MATU without 32H -> D56
        let matu_no_32h = EXAMPLE_3_MATU_BORROWER.replace(":32H:CHF4084000,\r\n", "");
        let msg = MT320::parse_from_block4(&matu_no_32h).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );

        // MATU with 30X -> D56
        let matu_with_30x = EXAMPLE_3_MATU_BORROWER
            .replace(":32H:CHF4084000,", ":32H:CHF4084000,\r\n:30X:20081218");
        let msg = MT320::parse_from_block4(&matu_with_30x).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );

        // ROLL without 32H -> D56
        let roll_no_32h = EXAMPLE_2_ROLL_BORROWER.replace(":32H:CHF1000000,\r\n", "");
        let msg = MT320::parse_from_block4(&roll_no_32h).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );
    }

    #[test]
    fn test_rule_c4_d57_maturity_sign() {
        // Borrower with negative 32H -> D57
        let bad_b = EXAMPLE_3_MATU_BORROWER.replace(":32H:CHF4084000,", ":32H:NCHF4084000,");
        let msg = MT320::parse_from_block4(&bad_b).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D57")
        );

        // Lender with positive 32H -> D57
        let bad_l = EXAMPLE_3_MATU_LENDER.replace(":32H:NCHF4084000,", ":32H:CHF4084000,");
        let msg = MT320::parse_from_block4(&bad_l).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D57")
        );

        // Zero allowed for both B and L
        let zero_l = EXAMPLE_3_MATU_LENDER.replace(":32H:NCHF4084000,", ":32H:CHF0,");
        let msg = MT320::parse_from_block4(&zero_l).unwrap();
        assert!(msg.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_rule_c5_d69_and_c6_d60() {
        // MATU with 30F + 38J -> D69
        let matu_with_30f = EXAMPLE_3_MATU_BORROWER
            .replace(":14D:360/360", ":14D:360/360\r\n:30F:20080918\r\n:38J:M003");
        let msg = MT320::parse_from_block4(&matu_with_30f).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D69")
        );

        // CONF with 30F but no 38J -> D60
        let conf_30f_only =
            EXAMPLE_1_CONF_BORROWER.replace(":14D:360/360", ":14D:360/360\r\n:30F:20080918");
        let msg = MT320::parse_from_block4(&conf_30f_only).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D60")
        );

        // CONF with 38J but no 30F -> D60
        let conf_38j_only =
            EXAMPLE_1_CONF_BORROWER.replace(":14D:360/360", ":14D:360/360\r\n:38J:M003");
        let msg = MT320::parse_from_block4(&conf_38j_only).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D60")
        );
    }

    #[test]
    fn test_rule_c7_e35_intermediary2_requires_56a() {
        let bad_c =
            EXAMPLE_1_CONF_BORROWER.replace(":57A:CITICHZZ", ":86A:DEUTDEFF\r\n:57A:CITICHZZ");
        let msg = MT320::parse_from_block4(&bad_c).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "E35")
        );
    }

    #[test]
    fn test_rule_c8_d74_broker() {
        // BROK without sequence H -> D74
        let brok_no_h = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:NEWT\r\n:94A:BROK");
        let msg = MT320::parse_from_block4(&brok_no_h).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D74")
        );

        // BROK with H but missing 88a -> D74
        let brok_no_88 = format!("{}\r\n:15H:\r\n:24D:BROK", brok_no_h);
        let msg = MT320::parse_from_block4(&brok_no_88).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D74")
        );

        // BROK with H and 88a (and no 71F) -> valid (71F is optional in MT320)
        let brok_valid = format!("{}\r\n:15H:\r\n:88A:HBUTHKHH", brok_no_h);
        let msg = MT320::parse_from_block4(&brok_valid).unwrap();
        assert!(msg.validate_network_rules(false).is_empty());

        // BILA with 71F -> D74
        let bila_with_71f = format!("{}\r\n:15H:\r\n:71F:CHF100,", EXAMPLE_1_CONF_BORROWER);
        let msg = MT320::parse_from_block4(&bila_with_71f).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D74")
        );
    }

    #[test]
    fn test_rule_c9_c02_and_c10_c98_and_c11_d96_and_t36_t22() {
        // C9: 34E currency mismatch -> C02
        let ccy_mismatch = EXAMPLE_1_CONF_BORROWER.replace(":34E:CHF210000,", ":34E:EUR210000,");
        let msg = MT320::parse_from_block4(&ccy_mismatch).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "C02")
        );

        // C10: empty sequence H -> C98
        let empty_h = format!("{}\r\n:15H:", EXAMPLE_1_CONF_BORROWER);
        let msg = MT320::parse_from_block4(&empty_h).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "C98")
        );

        // C11: sequence I with 0 payments -> C32
        let empty_i = format!(
            "{}\r\n:15I:\r\n:18A:0\r\n:57A:CITICHZZ",
            EXAMPLE_1_CONF_BORROWER
        );
        let msg = MT320::parse_from_block4(&empty_i).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "C32")
        );

        // D96: 18A != payments count -> D96
        let bad_18a = format!(
            "{}\r\n:15I:\r\n:18A:3\r\n:30F:20080918\r\n:32H:CHF500,\r\n:57A:CITICHZZ",
            EXAMPLE_1_CONF_BORROWER
        );
        let msg = MT320::parse_from_block4(&bad_18a).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D96")
        );

        // T36: 22A:EXOP not allowed in MT320
        let exop = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:EXOP");
        let msg = MT320::parse_from_block4(&exop).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T36")
        );

        // T22: 22C ref code mismatch with 37G
        let bad_t22 = EXAMPLE_1_CONF_BORROWER.replace(":37G:4,2", ":37G:4,5");
        let msg = MT320::parse_from_block4(&bad_t22).unwrap();
        assert!(
            msg.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T22")
        );

        // T22: zero rate -> 0000
        let zero_rate = EXAMPLE_1_CONF_BORROWER
            .replace(":22C:BSUIPP0042CITIZZ", ":22C:BSUIPP0000CITIZZ")
            .replace(":34E:CHF210000,", ":34E:CHF0,")
            .replace(":37G:4,2", ":37G:0,");
        let msg = MT320::parse_from_block4(&zero_rate).unwrap();
        assert!(msg.validate_network_rules(false).is_empty());

        // T22: negative rate -> uses rate digits
        let neg_rate = EXAMPLE_1_CONF_BORROWER.replace(":37G:4,2", ":37G:N4,2");
        let msg = MT320::parse_from_block4(&neg_rate).unwrap();
        assert!(msg.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_mrg_example_4_floating_rate_loan() {
        // MRG Example 4, Message 1: Floating Rate Loan Opening Confirmation
        let msg1_raw = "\
:15A:\r\n\
:20:FLT456789\r\n\
:22A:NEWT\r\n\
:22B:CONF\r\n\
:22C:BANALL0000BANBPP\r\n\
:82A:BANALULL\r\n\
:87A:BANBFRPP\r\n\
:77D:/FLTR/\r\n\
:15B:\r\n\
:17R:L\r\n\
:30T:20080104\r\n\
:30V:20080107\r\n\
:30P:20080207\r\n\
:32B:EUR5000000,\r\n\
:30X:20080207\r\n\
:34E:EUR0,\r\n\
:37G:0,\r\n\
:14D:ACT/365\r\n\
:15C:\r\n\
:57A:BANALULL\r\n\
:15D:\r\n\
:57A:BANALULL";

        let msg1 = MT320::parse_from_block4(msg1_raw).unwrap();
        assert!(msg1.validate_network_rules(false).is_empty());
        assert_eq!(msg1.field_34e.amount, 0.0);
        assert_eq!(msg1.field_37g.rate, 0.0);
        let reparsed = MT320::parse_from_block4(&msg1.to_mt_string()).unwrap();
        assert_eq!(msg1, reparsed);
        let from_json: MT320 =
            serde_json::from_str(&serde_json::to_string(&msg1).unwrap()).unwrap();
        assert_eq!(msg1, from_json);

        // MRG Example 4, Message 2: Floating Rate Loan Maturity Confirmation
        // Note: MRG p.498 prints 22C as BANALL0000BANBPP (copy-paste from opening);
        // with 37G:3,7541, T22 expects 7541 (BANALL7541BANBPP).
        let msg2_valid_raw = "\
:15A:\r\n\
:20:FLT456790\r\n\
:21:FLT456789\r\n\
:22A:NEWT\r\n\
:22B:MATU\r\n\
:22C:BANALL7541BANBPP\r\n\
:82A:BANALULL\r\n\
:87A:BANBFRPP\r\n\
:77D:/FLTR/\r\n\
:15B:\r\n\
:17R:L\r\n\
:30T:20080104\r\n\
:30V:20080107\r\n\
:30P:20080207\r\n\
:32B:EUR5000000,\r\n\
:32H:NEUR5015942,\r\n\
:34E:NEUR15942,\r\n\
:37G:3,7541\r\n\
:14D:ACT/365\r\n\
:15C:\r\n\
:57A:BANALULL\r\n\
:15D:\r\n\
:57A:BANALULL";

        let msg2 = MT320::parse_from_block4(msg2_valid_raw).unwrap();
        assert!(msg2.validate_network_rules(false).is_empty());
        let reparsed2 = MT320::parse_from_block4(&msg2.to_mt_string()).unwrap();
        assert_eq!(msg2, reparsed2);
        let from_json2: MT320 =
            serde_json::from_str(&serde_json::to_string(&msg2).unwrap()).unwrap();
        assert_eq!(msg2, from_json2);

        // Verify MRG p.498 0000 reference triggers T22 when 37G is 3,7541
        let msg2_typo = MT320::parse_from_block4(
            &msg2_valid_raw.replace(":22C:BANALL7541BANBPP", ":22C:BANALL0000BANBPP"),
        )
        .unwrap();
        assert!(
            msg2_typo
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T22")
        );
    }

    #[test]
    fn test_zero_decimal_jpy_and_three_decimal_kwd_roundtrips() {
        let jpy_full = "\
:15A:\r\n\
:20:JPY320REF01\r\n\
:21:JPY320ORIG1\r\n\
:22A:NEWT\r\n\
:94A:BROK\r\n\
:22B:ROLL\r\n\
:22C:ANYBBB0125SAVEZZ\r\n\
:82A:BSUIFRPP\r\n\
:87A:CITICHZZ\r\n\
:15B:\r\n\
:17R:B\r\n\
:30T:20260613\r\n\
:30V:20260618\r\n\
:30P:20261218\r\n\
:32B:JPY100000000,\r\n\
:32H:JPY5000000,\r\n\
:30X:20260918\r\n\
:34E:JPY312500,\r\n\
:37G:1,25\r\n\
:14D:ACT/365\r\n\
:15C:\r\n\
:57A:CITICHZZ\r\n\
:15D:\r\n\
:57A:BSUICH22\r\n\
:15G:\r\n\
:37L:20,\r\n\
:33B:JPY250000,\r\n\
:36:0,0065\r\n\
:33E:JPY62500,\r\n\
:15H:\r\n\
:88A:HBUTHKHH\r\n\
:71F:JPY15000,\r\n\
:34C:CHAR/JPY3000,\r\n\
:15I:\r\n\
:18A:1\r\n\
:30F:20260618\r\n\
:32H:JPY10000,\r\n\
:57A:CITICHZZ";

        let jpy_msg = MT320::parse_from_block4(jpy_full).unwrap();
        assert!(jpy_msg.validate_network_rules(false).is_empty());
        let mt_str = jpy_msg.to_mt_string();
        assert!(mt_str.contains(":32H:JPY5000000,\r\n"));
        assert!(mt_str.contains(":34E:JPY312500,\r\n"));
        assert!(mt_str.contains(":33E:JPY62500,\r\n"));
        assert!(mt_str.contains(":34C:CHAR/JPY3000,\r\n"));
        assert!(mt_str.contains(":32H:JPY10000,\r\n"));
        let reparsed = MT320::parse_from_block4(&mt_str).unwrap();
        assert_eq!(jpy_msg, reparsed);
        let from_json: MT320 =
            serde_json::from_str(&serde_json::to_string(&jpy_msg).unwrap()).unwrap();
        assert_eq!(jpy_msg, from_json);

        // 3-decimal currency (KWD) round-trip across 32B/32H/34E/33B/33E/71F/34C/Seq I 32H
        let kwd_full = jpy_full
            .replace("JPY100000000,", "KWD100000,125")
            .replace("JPY5000000,", "KWD5000,250")
            .replace("JPY312500,", "KWD312,500")
            .replace("JPY250000,", "KWD250,125")
            .replace("JPY62500,", "KWD62,500")
            .replace("JPY15000,", "KWD15,250")
            .replace("JPY3000,", "KWD3,125")
            .replace("JPY10000,", "KWD10,500");
        let kwd_msg = MT320::parse_from_block4(&kwd_full).unwrap();
        assert!(kwd_msg.validate_network_rules(false).is_empty());
        let reparsed_kwd = MT320::parse_from_block4(&kwd_msg.to_mt_string()).unwrap();
        assert_eq!(kwd_msg, reparsed_kwd);
    }

    #[test]
    fn test_parsed_swift_message_full_roundtrip() {
        let full = format!(
            "{{1:F01BSUIFRPPXXXX0001000001}}{{2:I320CITICHZZXXXXN}}{{4:\r\n{}\r\n-}}",
            EXAMPLE_2_ROLL_BORROWER
        );
        let parsed = SwiftParser::parse_auto(&full).unwrap();
        assert_eq!(parsed.message_type(), "320");
        assert!(parsed.validate().is_valid);

        let json_val = serde_json::to_value(&parsed).unwrap();
        assert_eq!(json_val["mt_type"], "320");
        let parsed_back: crate::ParsedSwiftMessage = serde_json::from_value(json_val).unwrap();
        let mt320_msg = parsed_back.into_mt320().unwrap();
        let regenerated = mt320_msg.to_mt_message();
        let reparsed = SwiftParser::parse_auto(&regenerated).unwrap();
        assert_eq!(reparsed.message_type(), "320");
        assert_eq!(reparsed.as_mt320().unwrap().fields, mt320_msg.fields);
    }

    #[cfg(feature = "jsonschema")]
    #[test]
    fn test_mt320_json_schema_generation() {
        let schema = schemars::schema_for!(crate::SwiftMessage<MT320>);
        let val = serde_json::to_value(&schema).unwrap();
        let s = serde_json::to_string(&val).unwrap();
        assert!(s.contains("MT320"));
        for key in [
            "22B",
            "17R",
            "37G",
            "14D",
            "sequence_c",
            "sequence_d",
            "sequence_g",
            "sequence_h",
            "sequence_i",
        ] {
            assert!(s.contains(key), "JSON schema missing property {}", key);
        }
    }

    #[test]
    fn test_negative_parser_and_malformed_inputs() {
        // Disallowed party options for MT320
        for (old, bad) in [
            (":82A:BSUIFRPP", ":82B:BSUIFRPP"),
            (":87A:CITICHZZ", ":87B:CITICHZZ"),
            (":82A:BSUIFRPP", ":82A:BSUIFRPP\r\n:83B:FUNDGB21"),
            (":53A:BSUICH22", ":53B:/12345"),
            (":57A:CITICHZZ", ":56C:/12345\r\n:57A:CITICHZZ"),
            (":57A:CITICHZZ", ":57B:/12345"),
            (":57A:CITICHZZ", ":57C:/12345"),
            (":57A:CITICHZZ", ":57A:CITICHZZ\r\n:58B:/12345"),
            (
                ":57A:CITICHZZ",
                ":56A:UBSWCHZH\r\n:86B:/12345\r\n:57A:CITICHZZ",
            ),
        ] {
            let bad_msg = EXAMPLE_1_CONF_BORROWER.replace(old, bad);
            assert!(
                MT320::parse_from_block4(&bad_msg).is_err(),
                "Expected parse error for {}",
                bad
            );
        }

        // Disallowed 88B in Sequence H
        let bad_88b = format!("{}\r\n:15H:\r\n:88B:/12345", EXAMPLE_1_CONF_BORROWER);
        assert!(MT320::parse_from_block4(&bad_88b).is_err());

        // Sequence I must NOT accept 58A (MRG p.415)
        let seq_i_with_58a = format!(
            "{}\r\n:15I:\r\n:18A:1\r\n:30F:20080918\r\n:32H:CHF500,\r\n:57A:CITICHZZ\r\n:58A:BSUIFRPP",
            EXAMPLE_1_CONF_BORROWER
        );
        assert!(MT320::parse_from_block4(&seq_i_with_58a).is_err());

        // Missing mandatory sequences / mandatory 57a / trailing unknown field
        assert!(
            MT320::parse_from_block4(&EXAMPLE_1_CONF_BORROWER.replace(":15B:", ":99Z:X")).is_err()
        );
        assert!(
            MT320::parse_from_block4(&EXAMPLE_1_CONF_BORROWER.replace(":15C:", ":99Z:X")).is_err()
        );
        assert!(
            MT320::parse_from_block4(&EXAMPLE_1_CONF_BORROWER.replace(":15D:", ":99Z:X")).is_err()
        );
        assert!(
            MT320::parse_from_block4(&EXAMPLE_1_CONF_BORROWER.replace(":57A:CITICHZZ\r\n", ""))
                .is_err()
        );
        assert!(
            MT320::parse_from_block4(&format!("{}\r\n:79:TRAILING", EXAMPLE_1_CONF_BORROWER))
                .is_err()
        );
    }

    #[test]
    fn test_field_77d_codes_and_exhaustive_network_rules() {
        // Field 77D recognized MT320 codes
        for code in ["/FIDU/", "/FLTR/", "/TBIL/", "/WITH/"] {
            let raw = EXAMPLE_1_CONF_BORROWER.replace(":15B:", &format!(":77D:{}\r\n:15B:", code));
            let msg = MT320::parse_from_block4(&raw).unwrap();
            assert!(msg.validate_network_rules(false).is_empty());
        }

        // C1 (D70): CONF+NEWT with 21 is ok; CONF+CANC/DUPL without 21 -> D70; MATU+NEWT without 21 -> D70
        let conf_newt_with_21 =
            EXAMPLE_1_CONF_BORROWER.replace(":20:LD000618", ":20:LD000618\r\n:21:ORIGREF1");
        assert!(
            MT320::parse_from_block4(&conf_newt_with_21)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        for op in ["CANC", "DUPL"] {
            let raw = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", &format!(":22A:{}", op));
            assert!(
                MT320::parse_from_block4(&raw)
                    .unwrap()
                    .validate_network_rules(false)
                    .iter()
                    .any(|e| e.error_code() == "D70")
            );
        }
        let matu_no_21 = EXAMPLE_3_MATU_BORROWER.replace(":21:LD010618\r\n", "");
        assert!(
            MT320::parse_from_block4(&matu_no_21)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D70")
        );

        // C2 (D72): BILA without 21N is ok
        let bila_no_21n = EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:NEWT\r\n:94A:BILA");
        assert!(
            MT320::parse_from_block4(&bila_no_21n)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // C3 (D56): ROLL without 30X -> D56
        let roll_no_30x = EXAMPLE_2_ROLL_BORROWER.replace(":30X:20081218\r\n", "");
        assert!(
            MT320::parse_from_block4(&roll_no_30x)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "D56")
        );

        // C4 (D57): MATU+B zero ok; ROLL+B negative ok; ROLL+L positive/zero ok
        let matu_b_zero = EXAMPLE_3_MATU_BORROWER.replace(":32H:CHF4084000,", ":32H:CHF0,");
        assert!(
            MT320::parse_from_block4(&matu_b_zero)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        let roll_b_neg = EXAMPLE_2_ROLL_BORROWER.replace(":32H:CHF1000000,", ":32H:NCHF1000000,");
        assert!(
            MT320::parse_from_block4(&roll_b_neg)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        let roll_l_pos = EXAMPLE_2_ROLL_LENDER.replace(":32H:NCHF1000000,", ":32H:CHF1000000,");
        assert!(
            MT320::parse_from_block4(&roll_l_pos)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        let roll_l_zero = EXAMPLE_2_ROLL_LENDER.replace(":32H:NCHF1000000,", ":32H:CHF0,");
        assert!(
            MT320::parse_from_block4(&roll_l_zero)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // C6 (D60): CONF with 30F + 38J:D030 ok
        let conf_30f_38j = EXAMPLE_1_CONF_BORROWER
            .replace(":14D:360/360", ":14D:360/360\r\n:30F:20080918\r\n:38J:D030");
        assert!(
            MT320::parse_from_block4(&conf_30f_38j)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // C7 (E35): 86a without 56a across ALL 5 sequences (C, D, E, F, I)
        let bad_d =
            EXAMPLE_1_CONF_BORROWER.replace(":57A:BSUICH22", ":86A:DEUTDEFF\r\n:57A:BSUICH22");
        assert!(
            MT320::parse_from_block4(&bad_d)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "E35")
        );
        for seq_tag in ["15E", "15F"] {
            let bad_ef = format!(
                "{}\r\n:{}: \r\n:86A:DEUTDEFF\r\n:57A:CITICHZZ",
                EXAMPLE_1_CONF_BORROWER, seq_tag
            )
            .replace(": \r\n", ":\r\n");
            assert!(
                MT320::parse_from_block4(&bad_ef)
                    .unwrap()
                    .validate_network_rules(false)
                    .iter()
                    .any(|e| e.error_code() == "E35")
            );
        }
        let bad_i = format!(
            "{}\r\n:15I:\r\n:18A:1\r\n:30F:20080918\r\n:32H:CHF500,\r\n:86A:DEUTDEFF\r\n:57A:CITICHZZ",
            EXAMPLE_1_CONF_BORROWER
        );
        assert!(
            MT320::parse_from_block4(&bad_i)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "E35")
        );

        // C8 (D74): AGNT+71F -> D74, BILA+71F -> D74, BILA+88A without 71F -> ok, BROK+88A+71F -> ok
        for scope in ["AGNT", "BILA"] {
            let with_71f = format!(
                "{}\r\n:15H:\r\n:71F:CHF100,",
                EXAMPLE_1_CONF_BORROWER
                    .replace(":22A:NEWT", &format!(":22A:NEWT\r\n:94A:{}", scope))
                    .replace(
                        ":22C:BSUIPP0042CITIZZ",
                        ":22C:BSUIPP0042CITIZZ\r\n:21N:CON1"
                    )
            );
            assert!(
                MT320::parse_from_block4(&with_71f)
                    .unwrap()
                    .validate_network_rules(false)
                    .iter()
                    .any(|e| e.error_code() == "D74")
            );
        }
        let bila_with_88a = format!("{}\r\n:15H:\r\n:88A:HBUTHKHH", bila_no_21n);
        assert!(
            MT320::parse_from_block4(&bila_with_88a)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        let brok_with_71f = format!(
            "{}\r\n:15H:\r\n:88A:HBUTHKHH\r\n:71F:CHF100,",
            EXAMPLE_1_CONF_BORROWER.replace(":22A:NEWT", ":22A:NEWT\r\n:94A:BROK")
        );
        assert!(
            MT320::parse_from_block4(&brok_with_71f)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // C9 (C02): mismatch in 32H (Seq B) and 71F (Seq H); non-C9 currencies (33E, 34C, Seq I 32H) ok
        let bad_32h_ccy = EXAMPLE_3_MATU_BORROWER.replace(":32H:CHF4084000,", ":32H:EUR4084000,");
        assert!(
            MT320::parse_from_block4(&bad_32h_ccy)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "C02")
        );
        let bad_71f_ccy = brok_with_71f.replace(":71F:CHF100,", ":71F:EUR100,");
        assert!(
            MT320::parse_from_block4(&bad_71f_ccy)
                .unwrap()
                .validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "C02")
        );
        let cross_ccy_fees = format!(
            "{}\r\n:15G:\r\n:37L:15,\r\n:33B:CHF178500,\r\n:36:1,1\r\n:33E:USD34650,\r\n:15H:\r\n:34C:CHAR/USD50,\r\n:15I:\r\n:18A:1\r\n:30F:20080618\r\n:32H:EUR200,\r\n:57A:CITICHZZ",
            EXAMPLE_1_CONF_BORROWER
        );
        assert!(
            MT320::parse_from_block4(&cross_ccy_fees)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // C10 (C98): :15H: with only 34C or only 72 is valid
        for h_body in [":34C:CHAR/CHF50,", ":72:/TIME/1200"] {
            let raw = format!("{}\r\n:15H:\r\n{}", EXAMPLE_1_CONF_BORROWER, h_body);
            assert!(
                MT320::parse_from_block4(&raw)
                    .unwrap()
                    .validate_network_rules(false)
                    .is_empty()
            );
        }

        // T22 rate derivation edge cases: 10,0 -> 0001, 0,05 -> 0005
        let t22_10 = EXAMPLE_1_CONF_BORROWER
            .replace(":22C:BSUIPP0042CITIZZ", ":22C:BSUIPP0001CITIZZ")
            .replace(":37G:4,2", ":37G:10,");
        assert!(
            MT320::parse_from_block4(&t22_10)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );
        let t22_005 = EXAMPLE_1_CONF_BORROWER
            .replace(":22C:BSUIPP0042CITIZZ", ":22C:BSUIPP0005CITIZZ")
            .replace(":37G:4,2", ":37G:0,05");
        assert!(
            MT320::parse_from_block4(&t22_005)
                .unwrap()
                .validate_network_rules(false)
                .is_empty()
        );

        // T14 programmatic zero-with-N checks across 32H (Seq B), 34E, 37G, and Seq I 32H
        let mut m = MT320::parse_from_block4(EXAMPLE_2_ROLL_BORROWER).unwrap();
        m.field_32h.as_mut().unwrap().negative = true;
        m.field_32h.as_mut().unwrap().amount = 0.0;
        assert!(
            m.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T14")
        );

        let mut m = MT320::parse_from_block4(EXAMPLE_1_CONF_BORROWER).unwrap();
        m.field_34e.negative = true;
        m.field_34e.amount = 0.0;
        assert!(
            m.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T14")
        );

        let mut m = MT320::parse_from_block4(EXAMPLE_1_CONF_BORROWER).unwrap();
        m.field_37g.negative = true;
        m.field_37g.rate = 0.0;
        assert!(
            m.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T14")
        );

        let mut m = MT320::parse_from_block4(&cross_ccy_fees).unwrap();
        m.sequence_i.as_mut().unwrap().payments[0]
            .field_32h
            .negative = true;
        m.sequence_i.as_mut().unwrap().payments[0].field_32h.amount = 0.0;
        assert!(
            m.validate_network_rules(false)
                .iter()
                .any(|e| e.error_code() == "T14")
        );

        // stop_on_first_error: multi-violation message returns 1 vs >= 4 errors
        let multi_bad = EXAMPLE_1_CONF_BORROWER
            .replace(":22A:NEWT", ":22A:EXOP\r\n:94A:AGNT") // T36 + D70 + D72 + D74 (if 71F)
            .replace(":34E:CHF210000,", ":34E:EUR210000,") // C02
            .replace(":37G:4,2", ":37G:4,9"); // T22
        let multi_msg = MT320::parse_from_block4(&multi_bad).unwrap();
        assert_eq!(multi_msg.validate_network_rules(true).len(), 1);
        assert!(multi_msg.validate_network_rules(false).len() >= 4);
    }
}
