use crate::errors::{ParseError, SwiftValidationError};
use crate::fields::*;
use crate::parser::MessageParser;
use crate::parser::utils::*;
use serde::{Deserialize, Serialize};

/// Subsequence E1a1 - Prior Unique Transaction Identifier (MT300 Sequence E)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300PriorUti {
    /// PUTI Namespace/Issuer Code (Field 22P)
    #[serde(rename = "22P")]
    pub field_22p: Field22P,

    /// Prior Transaction Identifier (Field 22R)
    #[serde(rename = "22R")]
    pub field_22r: Field22R,
}

/// Subsequence E1a - Unique Transaction Identifier (MT300 Sequence E)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300Uti {
    /// UTI Namespace/Issuer Code (Field 22M)
    #[serde(rename = "22M")]
    pub field_22m: Field22M,

    /// Transaction Identifier (Field 22N)
    #[serde(rename = "22N")]
    pub field_22n: Field22N,

    /// Optional repetitive subsequence E1a1 - Prior Unique Transaction Identifier
    #[serde(rename = "prior_utis", default, skip_serializing_if = "Vec::is_empty")]
    pub prior_utis: Vec<MT300PriorUti>,
}

/// Subsequence E1 - Reporting Parties (MT300 Sequence E)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300ReportingParty {
    /// Reporting Jurisdiction (Field 22L)
    #[serde(rename = "22L")]
    pub field_22l: Field22L,

    /// Reporting Party (Field 91a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_91: Option<Field91ReportingParty>,

    /// Optional repetitive subsequence E1a - Unique Transaction Identifier
    #[serde(rename = "utis", default, skip_serializing_if = "Vec::is_empty")]
    pub utis: Vec<MT300Uti>,
}

/// Sequence D - Split Settlement repetition (MT300)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300SplitSettlement {
    /// Buy (Sell) Indicator (Field 17A)
    #[serde(rename = "17A")]
    pub field_17a: Field17A,

    /// Currency, Amount (Field 32B)
    #[serde(rename = "32B")]
    pub field_32b: Field32B,

    /// Delivery Agent (Field 53a, options A/D/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentADJ>,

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

/// Sequence D - Split Settlement Details (MT300)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300SequenceD {
    /// New Sequence marker (Field 15D)
    #[serde(rename = "15D", default)]
    pub field_15d: Field15D,

    /// Repetitive split settlement details
    #[serde(rename = "settlements")]
    pub settlements: Vec<MT300SplitSettlement>,

    /// Number of Settlements (Field 16A) - must equal the repetition count (D96)
    #[serde(rename = "16A")]
    pub field_16a: Field16A,
}

/// Sequence C - Optional General Information (MT300)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300SequenceC {
    /// New Sequence marker (Field 15C)
    #[serde(rename = "15C", default)]
    pub field_15c: Field15C,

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

    /// Broker Identification (Field 88a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_88: Option<Field88Broker>,

    /// Broker's Commission (Field 71F)
    #[serde(rename = "71F", skip_serializing_if = "Option::is_none")]
    pub field_71f: Option<Field71F>,

    /// Counterparty's Reference (Field 26H)
    #[serde(rename = "26H", skip_serializing_if = "Option::is_none")]
    pub field_26h: Option<Field26H>,

    /// Broker's Reference (Field 21G)
    #[serde(rename = "21G", skip_serializing_if = "Option::is_none")]
    pub field_21g: Option<Field21G>,

    /// Sender to Receiver Information (Field 72)
    #[serde(rename = "72", skip_serializing_if = "Option::is_none")]
    pub field_72: Option<Field72>,
}

/// Sequence E - Reporting Information (MT300)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300SequenceE {
    /// New Sequence marker (Field 15E)
    #[serde(rename = "15E", default)]
    pub field_15e: Field15E,

    /// Optional repetitive subsequence E1 - Reporting Parties
    #[serde(
        rename = "reporting_parties",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub reporting_parties: Vec<MT300ReportingParty>,

    /// Central Counterparty Clearing House (Field 81a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_81: Option<Field81CCP>,

    /// Clearing Broker (Field 89a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_89: Option<Field89ClearingBroker>,

    /// Clearing Exception Party (Field 96a)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_96: Option<Field96ClearingException>,

    /// Clearing Broker Identification (Field 22S, repetitive)
    #[serde(rename = "22S", default, skip_serializing_if = "Vec::is_empty")]
    pub field_22s: Vec<Field22S>,

    /// Cleared Product Identification (Field 22T)
    #[serde(rename = "22T", skip_serializing_if = "Option::is_none")]
    pub field_22t: Option<Field22T>,

    /// Clearing Threshold Indicator (Field 17E)
    #[serde(rename = "17E", skip_serializing_if = "Option::is_none")]
    pub field_17e: Option<Field17E>,

    /// Underlying Product Identifier (Field 22U)
    #[serde(rename = "22U", skip_serializing_if = "Option::is_none")]
    pub field_22u: Option<Field22U>,

    /// Identification of Financial Instrument (Field 35B)
    #[serde(rename = "35B", skip_serializing_if = "Option::is_none")]
    pub field_35b: Option<Field35B>,

    /// Allocation Indicator (Field 17H)
    #[serde(rename = "17H", skip_serializing_if = "Option::is_none")]
    pub field_17h: Option<Field17H>,

    /// Collateralisation Indicator (Field 17P)
    #[serde(rename = "17P", skip_serializing_if = "Option::is_none")]
    pub field_17p: Option<Field17P>,

    /// Execution Venue (Field 22V)
    #[serde(rename = "22V", skip_serializing_if = "Option::is_none")]
    pub field_22v: Option<Field22V>,

    /// Execution Timestamp (Field 98D)
    #[serde(rename = "98D", skip_serializing_if = "Option::is_none")]
    pub field_98d: Option<Field98D>,

    /// Non Standard Flag (Field 17W)
    #[serde(rename = "17W", skip_serializing_if = "Option::is_none")]
    pub field_17w: Option<Field17W>,

    /// Link Swap Identification (Field 22W)
    #[serde(rename = "22W", skip_serializing_if = "Option::is_none")]
    pub field_22w: Option<Field22W>,

    /// Financial Nature of the Counterparty Indicator (Field 17Y)
    #[serde(rename = "17Y", skip_serializing_if = "Option::is_none")]
    pub field_17y: Option<Field17Y>,

    /// Collateral Portfolio Indicator (Field 17Z)
    #[serde(rename = "17Z", skip_serializing_if = "Option::is_none")]
    pub field_17z: Option<Field17Z>,

    /// Collateral Portfolio Code (Field 22Q)
    #[serde(rename = "22Q", skip_serializing_if = "Option::is_none")]
    pub field_22q: Option<Field22Q>,

    /// Portfolio Compression Indicator (Field 17L)
    #[serde(rename = "17L", skip_serializing_if = "Option::is_none")]
    pub field_17l: Option<Field17L>,

    /// Corporate Sector Indicator (Field 17M)
    #[serde(rename = "17M", skip_serializing_if = "Option::is_none")]
    pub field_17m: Option<Field17M>,

    /// Trade with Non-EEA Counterparty Indicator (Field 17Q)
    #[serde(rename = "17Q", skip_serializing_if = "Option::is_none")]
    pub field_17q: Option<Field17Q>,

    /// Intragroup Trade Indicator (Field 17S)
    #[serde(rename = "17S", skip_serializing_if = "Option::is_none")]
    pub field_17s: Option<Field17S>,

    /// Commercial or Treasury Financing Indicator (Field 17X)
    #[serde(rename = "17X", skip_serializing_if = "Option::is_none")]
    pub field_17x: Option<Field17X>,

    /// Confirmation Timestamp (Field 98G)
    #[serde(rename = "98G", skip_serializing_if = "Option::is_none")]
    pub field_98g: Option<Field98G>,

    /// Clearing Timestamp (Field 98H)
    #[serde(rename = "98H", skip_serializing_if = "Option::is_none")]
    pub field_98h: Option<Field98H>,

    /// Commission and Fees (Field 34C, repetitive)
    #[serde(rename = "34C", default, skip_serializing_if = "Vec::is_empty")]
    pub field_34c: Vec<Field34C>,

    /// Additional Reporting Information (Field 77A)
    #[serde(rename = "77A", skip_serializing_if = "Option::is_none")]
    pub field_77a: Option<Field77A>,
}

/// Sequence F - Post-Trade Events (MT300)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300SequenceF {
    /// New Sequence marker (Field 15F)
    #[serde(rename = "15F", default)]
    pub field_15f: Field15F,

    /// Event Type and Reference (Field 21H)
    #[serde(rename = "21H")]
    pub field_21h: Field21H,

    /// Underlying Liability Reference (Field 21F)
    #[serde(rename = "21F", skip_serializing_if = "Option::is_none")]
    pub field_21f: Option<Field21F>,

    /// Profit and Loss Settlement Date (Field 30F)
    #[serde(rename = "30F", skip_serializing_if = "Option::is_none")]
    pub field_30f: Option<Field30F>,

    /// Profit and Loss Settlement Amount (Field 32H)
    #[serde(rename = "32H", skip_serializing_if = "Option::is_none")]
    pub field_32h: Option<Field32H>,

    /// Outstanding Settlement Amount (Field 33E)
    #[serde(rename = "33E", skip_serializing_if = "Option::is_none")]
    pub field_33e: Option<Field33E>,
}

/// Subsequence B1 - Amount Bought (MT300 Sequence B)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300Bought {
    /// Currency, Amount Bought (Field 32B)
    #[serde(rename = "32B")]
    pub field_32b: Field32B,

    /// Delivery Agent (Field 53a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentAJ>,

    /// Intermediary (Field 56a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryAJ>,

    /// Receiving Agent (Field 57a, options A/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentAJ,
}

/// Subsequence B2 - Amount Sold (MT300 Sequence B)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300Sold {
    /// Currency, Amount Sold (Field 33B)
    #[serde(rename = "33B")]
    pub field_33b: Field33B,

    /// Delivery Agent (Field 53a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_53: Option<Field53DeliveryAgentAJ>,

    /// Intermediary (Field 56a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_56: Option<Field56IntermediaryAJ>,

    /// Receiving Agent (Field 57a, options A/J)
    #[serde(flatten)]
    pub field_57: Field57ReceivingAgentAJ,

    /// Beneficiary Institution (Field 58a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_58: Option<Field58BeneficiaryInstitutionAJ>,
}

/// **MT300: Foreign Exchange Confirmation**
///
/// Confirms a foreign exchange deal (spot, forward, swap, NDF) between two
/// parties. FIN Category 3 (Treasury Markets) message - not part of CBPR+.
///
/// **Usage:** FX deal confirmations, NDF opening/valuation confirmations,
/// brokered deals, split settlements, regulatory reporting (sequence E)
/// **Category:** Category 3 (Treasury Markets - FX, Money Markets and Derivatives)
///
/// Spec: SWIFT Standards MT November 2023, Message Reference Guide Volume 1
/// (MT 300 - MT 341), SR2023.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "jsonschema", derive(schemars::JsonSchema))]
pub struct MT300 {
    // ---------------------------------------------------------------
    // Sequence A - General Information
    // ---------------------------------------------------------------
    /// New Sequence marker (Field 15A)
    #[serde(rename = "15A", default)]
    pub field_15a: Field15A,

    /// Sender's Reference (Field 20)
    #[serde(rename = "20")]
    pub field_20: Field20,

    /// Related Reference (Field 21, mandatory when 22A is AMND/CANC - rule C1)
    #[serde(rename = "21", skip_serializing_if = "Option::is_none")]
    pub field_21: Option<Field21NoOption>,

    /// Type of Operation (Field 22A)
    #[serde(rename = "22A")]
    pub field_22a: Field22A,

    /// Scope of Operation (Field 94A)
    #[serde(rename = "94A", skip_serializing_if = "Option::is_none")]
    pub field_94a: Option<Field94A>,

    /// Common Reference (Field 22C)
    #[serde(rename = "22C")]
    pub field_22c: Field22C,

    /// Block Trade Indicator (Field 17T)
    #[serde(rename = "17T", skip_serializing_if = "Option::is_none")]
    pub field_17t: Option<Field17T>,

    /// Split Settlement Indicator (Field 17U)
    #[serde(rename = "17U", skip_serializing_if = "Option::is_none")]
    pub field_17u: Option<Field17U>,

    /// Payment versus Payment Settlement Indicator (Field 17I)
    #[serde(rename = "17I", skip_serializing_if = "Option::is_none")]
    pub field_17i: Option<Field17I>,

    /// Party A (Field 82a, options A/J)
    #[serde(flatten)]
    pub field_82: Field82Party,

    /// Party B (Field 87a, options A/J)
    #[serde(flatten)]
    pub field_87: Field87Party,

    /// Fund or Beneficiary Customer (Field 83a, options A/J)
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub field_83: Option<Field83Party>,

    /// Type, Date, Version of the Agreement (Field 77H)
    #[serde(rename = "77H", skip_serializing_if = "Option::is_none")]
    pub field_77h: Option<Field77H>,

    /// Terms and Conditions (Field 77D)
    #[serde(rename = "77D", skip_serializing_if = "Option::is_none")]
    pub field_77d: Option<Field77D>,

    /// Year of Definitions (Field 14C)
    #[serde(rename = "14C", skip_serializing_if = "Option::is_none")]
    pub field_14c: Option<Field14C>,

    /// Non-Deliverable Indicator (Field 17F)
    #[serde(rename = "17F", skip_serializing_if = "Option::is_none")]
    pub field_17f: Option<Field17F>,

    /// NDF Open Indicator (Field 17O)
    #[serde(rename = "17O", skip_serializing_if = "Option::is_none")]
    pub field_17o: Option<Field17O>,

    /// Settlement Currency (Field 32E)
    #[serde(rename = "32E", skip_serializing_if = "Option::is_none")]
    pub field_32e: Option<Field32E>,

    /// Valuation Date (Field 30U)
    #[serde(rename = "30U", skip_serializing_if = "Option::is_none")]
    pub field_30u: Option<Field30U>,

    /// Settlement Rate Source (Field 14S, max 2 occurrences - T10)
    #[serde(rename = "14S", skip_serializing_if = "Option::is_none")]
    pub field_14s: Option<Vec<Field14S>>,

    /// Calculation Agent (Field 26K)
    #[serde(rename = "26K", skip_serializing_if = "Option::is_none")]
    pub field_26k: Option<Field26K>,

    /// Reference to Opening Confirmation (Field 21A)
    #[serde(rename = "21A", skip_serializing_if = "Option::is_none")]
    pub field_21a: Option<Field21A>,

    /// Clearing or Settlement Session (Field 14E)
    #[serde(rename = "14E", skip_serializing_if = "Option::is_none")]
    pub field_14e: Option<Field14E>,

    // ---------------------------------------------------------------
    // Sequence B - Transaction Details
    // ---------------------------------------------------------------
    /// New Sequence marker (Field 15B)
    #[serde(rename = "15B", default)]
    pub field_15b: Field15B,

    /// Trade Date (Field 30T)
    #[serde(rename = "30T")]
    pub field_30t: Field30T,

    /// Value Date (Field 30V)
    #[serde(rename = "30V")]
    pub field_30v: Field30V,

    /// Exchange Rate (Field 36)
    #[serde(rename = "36")]
    pub field_36: Field36,

    /// Payment Clearing Centre (Field 39M)
    #[serde(rename = "39M", skip_serializing_if = "Option::is_none")]
    pub field_39m: Option<Field39M>,

    /// Digital Token Identifier (Field 35C, conditional - rule C9)
    #[serde(rename = "35C", skip_serializing_if = "Option::is_none")]
    pub field_35c: Option<Field35C>,

    /// Subsequence B1 - Amount Bought
    #[serde(rename = "b1")]
    pub subsequence_b1: MT300Bought,

    /// Subsequence B2 - Amount Sold
    #[serde(rename = "b2")]
    pub subsequence_b2: MT300Sold,

    // ---------------------------------------------------------------
    // Optional sequences
    // ---------------------------------------------------------------
    /// Sequence C - Optional General Information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_c: Option<MT300SequenceC>,

    /// Sequence D - Split Settlement Details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_d: Option<MT300SequenceD>,

    /// Sequence E - Reporting Information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_e: Option<MT300SequenceE>,

    /// Sequence F - Post-Trade Events
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence_f: Option<MT300SequenceF>,
}

impl MT300 {
    /// Parse MT300 from a raw Block 4 content string
    #[allow(clippy::too_many_lines)]
    pub fn parse_from_block4(block4: &str) -> Result<Self, ParseError> {
        let mut parser = MessageParser::new(block4, "300");

        // -----------------------------------------------------------
        // Sequence A - General Information
        // -----------------------------------------------------------
        let field_15a = parser.parse_field::<Field15A>("15A")?;
        let field_20 = parser.parse_field::<Field20>("20")?;
        let field_21 = parser.parse_optional_field::<Field21NoOption>("21")?;
        let field_22a = parser.parse_field::<Field22A>("22A")?;
        let field_94a = parser.parse_optional_field::<Field94A>("94A")?;
        let field_22c = parser.parse_field::<Field22C>("22C")?;
        let field_17t = parser.parse_optional_field::<Field17T>("17T")?;
        let field_17u = parser.parse_optional_field::<Field17U>("17U")?;
        let field_17i = parser.parse_optional_field::<Field17I>("17I")?;
        let field_82 = parser.parse_variant_field::<Field82Party>("82")?;
        let field_87 = parser.parse_variant_field::<Field87Party>("87")?;
        let field_83 = parser.parse_optional_variant_field::<Field83Party>("83")?;
        let field_77h = parser.parse_optional_field::<Field77H>("77H")?;
        let field_77d = parser.parse_optional_field::<Field77D>("77D")?;
        let field_14c = parser.parse_optional_field::<Field14C>("14C")?;
        let field_17f = parser.parse_optional_field::<Field17F>("17F")?;
        let field_17o = parser.parse_optional_field::<Field17O>("17O")?;
        let field_32e = parser.parse_optional_field::<Field32E>("32E")?;
        let field_30u = parser.parse_optional_field::<Field30U>("30U")?;

        // Field 14S may appear up to two times (T10)
        let mut rate_sources = Vec::new();
        // Field 14S may repeat (max 2 per T10)
        parser = parser.with_duplicates(true);
        while parser.detect_field("14S") {
            rate_sources.push(parser.parse_field::<Field14S>("14S")?);
        }
        parser = parser.with_duplicates(false);
        let field_14s = if rate_sources.is_empty() {
            None
        } else {
            Some(rate_sources)
        };

        let field_26k = parser.parse_optional_field::<Field26K>("26K")?;
        let field_21a = parser.parse_optional_field::<Field21A>("21A")?;
        let field_14e = parser.parse_optional_field::<Field14E>("14E")?;

        // -----------------------------------------------------------
        // Sequence B - Transaction Details (fields repeat in B1/B2,
        // so duplicates are enabled from here on)
        // -----------------------------------------------------------
        let field_15b = parser.parse_field::<Field15B>("15B")?;
        let field_30t = parser.parse_field::<Field30T>("30T")?;
        let field_30v = parser.parse_field::<Field30V>("30V")?;
        let field_36 = parser.parse_field::<Field36>("36")?;
        let field_39m = parser.parse_optional_field::<Field39M>("39M")?;
        let field_35c = parser.parse_optional_field::<Field35C>("35C")?;

        parser = parser.with_duplicates(true);

        // Subsequence B1 - Amount Bought
        let field_32b_b1 = parser.parse_field::<Field32B>("32B")?;
        let field_53_b1 = parser.parse_optional_variant_field::<Field53DeliveryAgentAJ>("53")?;
        let field_56_b1 = parser.parse_optional_variant_field::<Field56IntermediaryAJ>("56")?;
        let field_57_b1 = parser.parse_variant_field::<Field57ReceivingAgentAJ>("57")?;

        // Subsequence B2 - Amount Sold
        let field_33b_b2 = parser.parse_field::<Field33B>("33B")?;
        let field_53_b2 = parser.parse_optional_variant_field::<Field53DeliveryAgentAJ>("53")?;
        let field_56_b2 = parser.parse_optional_variant_field::<Field56IntermediaryAJ>("56")?;
        let field_57_b2 = parser.parse_variant_field::<Field57ReceivingAgentAJ>("57")?;
        let field_58_b2 =
            parser.parse_optional_variant_field::<Field58BeneficiaryInstitutionAJ>("58")?;

        // -----------------------------------------------------------
        // Optional Sequence C - Optional General Information
        // -----------------------------------------------------------
        let sequence_c = if parser.detect_field("15C") {
            let field_15c = parser.parse_field::<Field15C>("15C")?;
            let field_29a = parser.parse_optional_field::<Field29A>("29A")?;
            let field_24d = parser.parse_optional_field::<Field24D>("24D")?;
            let field_84 = parser.parse_optional_variant_field::<Field84DealingBranch>("84")?;
            let field_85 = parser.parse_optional_variant_field::<Field85DealingBranch>("85")?;
            let field_88 = parser.parse_optional_variant_field::<Field88Broker>("88")?;
            let field_71f = parser.parse_optional_field::<Field71F>("71F")?;
            let field_26h = parser.parse_optional_field::<Field26H>("26H")?;
            let field_21g = parser.parse_optional_field::<Field21G>("21G")?;
            let field_72 = parser.parse_optional_field::<Field72>("72")?;
            Some(MT300SequenceC {
                field_15c,
                field_29a,
                field_24d,
                field_84,
                field_85,
                field_88,
                field_71f,
                field_26h,
                field_21g,
                field_72,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence D - Split Settlement Details
        // -----------------------------------------------------------
        let sequence_d = if parser.detect_field("15D") {
            let field_15d = parser.parse_field::<Field15D>("15D")?;
            let mut settlements = Vec::new();
            while parser.detect_field("17A") {
                let field_17a = parser.parse_field::<Field17A>("17A")?;
                let field_32b = parser.parse_field::<Field32B>("32B")?;
                let field_53 =
                    parser.parse_optional_variant_field::<Field53DeliveryAgentADJ>("53")?;
                let field_56 =
                    parser.parse_optional_variant_field::<Field56IntermediaryADJ>("56")?;
                let field_57 = parser.parse_variant_field::<Field57ReceivingAgentADJ>("57")?;
                let field_58 = parser
                    .parse_optional_variant_field::<Field58BeneficiaryInstitutionADJ>("58")?;
                settlements.push(MT300SplitSettlement {
                    field_17a,
                    field_32b,
                    field_53,
                    field_56,
                    field_57,
                    field_58,
                });
            }
            let field_16a = parser.parse_field::<Field16A>("16A")?;
            Some(MT300SequenceD {
                field_15d,
                settlements,
                field_16a,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence E - Reporting Information
        // -----------------------------------------------------------
        let sequence_e = if parser.detect_field("15E") {
            let field_15e = parser.parse_field::<Field15E>("15E")?;

            // Optional repetitive subsequence E1 - Reporting Parties
            let mut reporting_parties = Vec::new();
            while parser.detect_field("22L") {
                let field_22l = parser.parse_field::<Field22L>("22L")?;
                let field_91 =
                    parser.parse_optional_variant_field::<Field91ReportingParty>("91")?;

                // Optional repetitive subsequence E1a - Unique Transaction Identifier
                let mut utis = Vec::new();
                while parser.detect_field("22M") {
                    let field_22m = parser.parse_field::<Field22M>("22M")?;
                    let field_22n = parser.parse_field::<Field22N>("22N")?;

                    // Optional repetitive subsequence E1a1 - Prior UTI
                    let mut prior_utis = Vec::new();
                    while parser.detect_field("22P") {
                        let field_22p = parser.parse_field::<Field22P>("22P")?;
                        let field_22r = parser.parse_field::<Field22R>("22R")?;
                        prior_utis.push(MT300PriorUti {
                            field_22p,
                            field_22r,
                        });
                    }
                    utis.push(MT300Uti {
                        field_22m,
                        field_22n,
                        prior_utis,
                    });
                }
                reporting_parties.push(MT300ReportingParty {
                    field_22l,
                    field_91,
                    utis,
                });
            }

            let field_81 = parser.parse_optional_variant_field::<Field81CCP>("81")?;
            let field_89 = parser.parse_optional_variant_field::<Field89ClearingBroker>("89")?;
            let field_96 = parser.parse_optional_variant_field::<Field96ClearingException>("96")?;

            let mut field_22s_vec = Vec::new();
            while parser.detect_field("22S") {
                field_22s_vec.push(parser.parse_field::<Field22S>("22S")?);
            }

            let field_22t = parser.parse_optional_field::<Field22T>("22T")?;
            let field_17e = parser.parse_optional_field::<Field17E>("17E")?;
            let field_22u = parser.parse_optional_field::<Field22U>("22U")?;
            let field_35b = parser.parse_optional_field::<Field35B>("35B")?;
            let field_17h = parser.parse_optional_field::<Field17H>("17H")?;
            let field_17p = parser.parse_optional_field::<Field17P>("17P")?;
            let field_22v = parser.parse_optional_field::<Field22V>("22V")?;
            let field_98d = parser.parse_optional_field::<Field98D>("98D")?;
            let field_17w = parser.parse_optional_field::<Field17W>("17W")?;
            let field_22w = parser.parse_optional_field::<Field22W>("22W")?;
            let field_17y = parser.parse_optional_field::<Field17Y>("17Y")?;
            let field_17z = parser.parse_optional_field::<Field17Z>("17Z")?;
            let field_22q = parser.parse_optional_field::<Field22Q>("22Q")?;
            let field_17l = parser.parse_optional_field::<Field17L>("17L")?;
            let field_17m = parser.parse_optional_field::<Field17M>("17M")?;
            let field_17q = parser.parse_optional_field::<Field17Q>("17Q")?;
            let field_17s = parser.parse_optional_field::<Field17S>("17S")?;
            let field_17x = parser.parse_optional_field::<Field17X>("17X")?;
            let field_98g = parser.parse_optional_field::<Field98G>("98G")?;
            let field_98h = parser.parse_optional_field::<Field98H>("98H")?;

            let mut field_34c_vec = Vec::new();
            while parser.detect_field("34C") {
                field_34c_vec.push(parser.parse_field::<Field34C>("34C")?);
            }

            let field_77a = parser.parse_optional_field::<Field77A>("77A")?;

            Some(MT300SequenceE {
                field_15e,
                reporting_parties,
                field_81,
                field_89,
                field_96,
                field_22s: field_22s_vec,
                field_22t,
                field_17e,
                field_22u,
                field_35b,
                field_17h,
                field_17p,
                field_22v,
                field_98d,
                field_17w,
                field_22w,
                field_17y,
                field_17z,
                field_22q,
                field_17l,
                field_17m,
                field_17q,
                field_17s,
                field_17x,
                field_98g,
                field_98h,
                field_34c: field_34c_vec,
                field_77a,
            })
        } else {
            None
        };

        // -----------------------------------------------------------
        // Optional Sequence F - Post-Trade Events
        // -----------------------------------------------------------
        let sequence_f = if parser.detect_field("15F") {
            let field_15f = parser.parse_field::<Field15F>("15F")?;
            let field_21h = parser.parse_field::<Field21H>("21H")?;
            let field_21f = parser.parse_optional_field::<Field21F>("21F")?;
            let field_30f = parser.parse_optional_field::<Field30F>("30F")?;
            let field_32h = parser.parse_optional_field::<Field32H>("32H")?;
            let field_33e = parser.parse_optional_field::<Field33E>("33E")?;
            Some(MT300SequenceF {
                field_15f,
                field_21h,
                field_21f,
                field_30f,
                field_32h,
                field_33e,
            })
        } else {
            None
        };

        verify_parser_complete(&parser)?;

        Ok(MT300 {
            field_15a,
            field_20,
            field_21,
            field_22a,
            field_94a,
            field_22c,
            field_17t,
            field_17u,
            field_17i,
            field_82,
            field_87,
            field_83,
            field_77h,
            field_77d,
            field_14c,
            field_17f,
            field_17o,
            field_32e,
            field_30u,
            field_14s,
            field_26k,
            field_21a,
            field_14e,
            field_15b,
            field_30t,
            field_30v,
            field_36,
            field_39m,
            field_35c,
            subsequence_b1: MT300Bought {
                field_32b: field_32b_b1,
                field_53: field_53_b1,
                field_56: field_56_b1,
                field_57: field_57_b1,
            },
            subsequence_b2: MT300Sold {
                field_33b: field_33b_b2,
                field_53: field_53_b2,
                field_56: field_56_b2,
                field_57: field_57_b2,
                field_58: field_58_b2,
            },
            sequence_c,
            sequence_d,
            sequence_e,
            sequence_f,
        })
    }

    // ========================================================================
    // NETWORK VALIDATION RULES (SR2023 MT300)
    // ========================================================================

    /// C1: Presence of field 21 depends on field 22A (Error code: D70)
    /// AMND/CANC -> field 21 mandatory; DUPL/EXOP/NEWT -> optional.
    fn validate_c1_related_reference(&self) -> Option<SwiftValidationError> {
        let requires_21 = matches!(self.field_22a.operation_type.as_str(), "AMND" | "CANC");
        if requires_21 && self.field_21.is_none() {
            return Some(SwiftValidationError::business_error(
                "D70",
                "21",
                vec!["22A".to_string()],
                "Field 21 (Related Reference) is mandatory when field 22A is AMND or CANC",
                "In sequence A, the presence of field 21 depends on field 22A: AMND/CANC -> mandatory, DUPL/EXOP/NEWT -> optional",
            ));
        }
        None
    }

    /// C2: Presence of sequence C, field 88a and field 71F depends on field
    /// 94A (Error code: D74). BROK -> sequence C and 88a mandatory, 71F
    /// optional; not present/AGNT/BILA -> sequence C and 88a optional, 71F
    /// not allowed.
    fn validate_c2_broker_scope(&self) -> Option<SwiftValidationError> {
        let is_brok = self
            .field_94a
            .as_ref()
            .map(|f| f.scope == "BROK")
            .unwrap_or(false);

        if is_brok {
            let seq_c_missing = self.sequence_c.is_none();
            let broker_missing = self
                .sequence_c
                .as_ref()
                .map(|c| c.field_88.is_none())
                .unwrap_or(true);
            if seq_c_missing || broker_missing {
                return Some(SwiftValidationError::business_error(
                    "D74",
                    "88a",
                    vec!["94A".to_string()],
                    "Field 94A is BROK: sequence C and field 88a are mandatory",
                    "When field 94A is BROK, sequence C and field 88a must be present and field 71F is optional",
                ));
            }
        } else if let Some(seq_c) = &self.sequence_c
            && seq_c.field_71f.is_some()
        {
            return Some(SwiftValidationError::business_error(
                "D74",
                "71F",
                vec!["94A".to_string()],
                "Field 71F is not allowed when field 94A is not BROK",
                "When field 94A is not present, AGNT or BILA, sequence C and field 88a are optional and field 71F is not allowed",
            ));
        }
        None
    }

    /// C3: Presence of sequence D depends on field 17U (Error code: D76).
    /// Y -> sequence D mandatory; N or not present -> not allowed.
    fn validate_c3_split_settlement(&self) -> Option<SwiftValidationError> {
        let split = self.field_17u.as_ref().map(|f| f.indicator).unwrap_or('N');
        match (split, self.sequence_d.is_some()) {
            ('Y', false) => Some(SwiftValidationError::business_error(
                "D76",
                "15D",
                vec!["17U".to_string()],
                "Field 17U is Y: sequence D (Split Settlement Details) is mandatory",
                "The presence of sequence D depends on field 17U: Y -> mandatory, N or not present -> not allowed",
            )),
            ('N', true) => Some(SwiftValidationError::business_error(
                "D76",
                "15D",
                vec!["17U".to_string()],
                "Field 17U is not Y: sequence D (Split Settlement Details) is not allowed",
                "The presence of sequence D depends on field 17U: Y -> mandatory, N or not present -> not allowed",
            )),
            _ => None,
        }
    }

    /// C4: In all optional sequences and subsequences, fields with status M
    /// must be present if the sequence/subsequence is present (Error code:
    /// C32). Enforced by the data model: mandatory fields are non-optional
    /// members of the corresponding sequence structs.
    fn validate_c4_mandatory_in_sequences(&self) -> Option<SwiftValidationError> {
        // Sequence D repetitions require 17A, 32B, 57a - enforced by parsing.
        // Subsequence E1/E1a/E1a1 require 22L / 22M+22N / 22P+22R - enforced
        // by parsing. Sequence F requires 21H - enforced by parsing.
        if let Some(seq_d) = &self.sequence_d
            && seq_d.settlements.is_empty()
        {
            return Some(SwiftValidationError::business_error(
                "C32",
                "17A",
                vec![],
                "Sequence D is present but has no settlement repetitions",
                "In all optional sequences and subsequences, the fields with status M must be present if the sequence or subsequence is present",
            ));
        }
        None
    }

    /// C5: In sequence E, if field 15E is present then at least one other
    /// field of sequence E must be present (Error code: C98).
    fn validate_c5_sequence_e_content(&self) -> Option<SwiftValidationError> {
        let Some(seq_e) = &self.sequence_e else {
            return None;
        };

        let has_content = !seq_e.reporting_parties.is_empty()
            || seq_e.field_81.is_some()
            || seq_e.field_89.is_some()
            || seq_e.field_96.is_some()
            || !seq_e.field_22s.is_empty()
            || seq_e.field_22t.is_some()
            || seq_e.field_17e.is_some()
            || seq_e.field_22u.is_some()
            || seq_e.field_35b.is_some()
            || seq_e.field_17h.is_some()
            || seq_e.field_17p.is_some()
            || seq_e.field_22v.is_some()
            || seq_e.field_98d.is_some()
            || seq_e.field_17w.is_some()
            || seq_e.field_22w.is_some()
            || seq_e.field_17y.is_some()
            || seq_e.field_17z.is_some()
            || seq_e.field_22q.is_some()
            || seq_e.field_17l.is_some()
            || seq_e.field_17m.is_some()
            || seq_e.field_17q.is_some()
            || seq_e.field_17s.is_some()
            || seq_e.field_17x.is_some()
            || seq_e.field_98g.is_some()
            || seq_e.field_98h.is_some()
            || !seq_e.field_34c.is_empty()
            || seq_e.field_77a.is_some();

        if !has_content {
            return Some(SwiftValidationError::business_error(
                "C98",
                "15E",
                vec![],
                "Sequence E is present but contains no other fields",
                "In sequence E, if field 15E is present then at least one of the other fields of sequence E must be present",
            ));
        }
        None
    }

    /// C6: In sequence E, when field 17Z is Y then 22Q must be present
    /// (Error code: C56).
    fn validate_c6_collateral_portfolio(&self) -> Option<SwiftValidationError> {
        let Some(seq_e) = &self.sequence_e else {
            return None;
        };
        let collateral_yn = seq_e.field_17z.as_ref().map(|f| f.indicator).unwrap_or('N');
        if collateral_yn == 'Y' && seq_e.field_22q.is_none() {
            return Some(SwiftValidationError::business_error(
                "C56",
                "22Q",
                vec!["17Z".to_string()],
                "Field 17Z is Y: field 22Q must be present in sequence E",
                "In sequence E, when field 17Z is \"Y\" then 22Q must be present",
            ));
        }
        None
    }

    /// C7: If field 17F is Y then field 17O must be present; otherwise field
    /// 17O is not allowed (Error code: C87).
    fn validate_c7_ndf_indicator(&self) -> Option<SwiftValidationError> {
        let f = self.field_17f.as_ref().map(|x| x.indicator).unwrap_or('N');
        match (f, &self.field_17o) {
            ('Y', None) => Some(SwiftValidationError::business_error(
                "C87",
                "17O",
                vec!["17F".to_string()],
                "Field 17F is Y: field 17O must be present",
                "If field 17F is present and contains \"Y\", then field 17O must also be present, otherwise field 17O is not allowed",
            )),
            (_, Some(_)) if f != 'Y' => Some(SwiftValidationError::business_error(
                "C87",
                "17O",
                vec!["17F".to_string()],
                "Field 17O is not allowed when field 17F is not Y",
                "If field 17F is present and contains \"Y\", then field 17O must also be present, otherwise field 17O is not allowed",
            )),
            _ => None,
        }
    }

    /// C8: Field 17O drives presence of 32E, 30U, 14S, 26K and 21A (Error
    /// code: C87). Y -> 32E/30U/14S(>=1) mandatory, 26K optional, 21A not
    /// allowed. N -> 21A mandatory, 32E/30U/14S/26K not allowed. Not present
    /// -> 32E/30U/14S/26K/21A not allowed.
    fn validate_c8_ndf_fields(&self) -> Option<SwiftValidationError> {
        let Some(field_17o) = &self.field_17o else {
            // 17O absent: 32E, 30U, 14S, 26K, 21A not allowed
            let present = [
                ("32E", self.field_32e.is_some()),
                ("30U", self.field_30u.is_some()),
                ("14S", self.field_14s.is_some()),
                ("26K", self.field_26k.is_some()),
                ("21A", self.field_21a.is_some()),
            ];
            return Self::c8_not_allowed(&present);
        };

        if field_17o.indicator == 'Y' {
            // 32E, 30U, at least one 14S mandatory; 26K optional; 21A not allowed
            if self.field_32e.is_none()
                || self.field_30u.is_none()
                || self
                    .field_14s
                    .as_ref()
                    .map(|v| v.is_empty())
                    .unwrap_or(true)
            {
                return Some(SwiftValidationError::business_error(
                    "C87",
                    "32E",
                    vec!["17O".to_string(), "30U".to_string(), "14S".to_string()],
                    "Field 17O is Y: fields 32E, 30U and at least one occurrence of 14S are mandatory",
                    "If 17O is present and contains \"Y\", then fields 32E, 30U, and at least one occurrence of 14S must also be present, field 26K is optional and field 21A is not allowed",
                ));
            }
            if self.field_21a.is_some() {
                return Some(SwiftValidationError::business_error(
                    "C87",
                    "21A",
                    vec!["17O".to_string()],
                    "Field 21A is not allowed when field 17O is Y",
                    "If 17O is present and contains \"Y\", then field 21A is not allowed",
                ));
            }
            None
        } else {
            // 17O = N: 21A mandatory; 32E, 30U, 14S, 26K not allowed
            if self.field_21a.is_none() {
                return Some(SwiftValidationError::business_error(
                    "C87",
                    "21A",
                    vec!["17O".to_string()],
                    "Field 17O is N: field 21A must be present",
                    "If 17O is present and contains \"N\", then field 21A must be present and fields 32E, 30U, 14S, and 26K are not allowed",
                ));
            }
            let present = [
                ("32E", self.field_32e.is_some()),
                ("30U", self.field_30u.is_some()),
                ("14S", self.field_14s.is_some()),
                ("26K", self.field_26k.is_some()),
            ];
            Self::c8_not_allowed(&present)
        }
    }

    /// Helper for C8: build an error when any listed field is present.
    fn c8_not_allowed(present: &[(&str, bool)]) -> Option<SwiftValidationError> {
        let found: Vec<&str> = present
            .iter()
            .filter(|(_, p)| *p)
            .map(|(tag, _)| *tag)
            .collect();
        if found.is_empty() {
            return None;
        }
        let field = found[0];
        let related: Vec<String> = vec!["17O".to_string()];
        Some(SwiftValidationError::business_error(
            "C87",
            field,
            related,
            "Fields 32E, 30U, 14S, 26K and 21A are not allowed for this value of field 17O",
            "The presence of fields 32E, 30U, 14S, 26K and 21A depends on field 17O",
        ))
    }

    /// C9: Field 35C may only be present if field 17F is Y and the currency
    /// in field 32B or 33B is XXX (Error code: C87).
    fn validate_c9_digital_token(&self) -> Option<SwiftValidationError> {
        self.field_35c.as_ref()?;
        let f = self.field_17f.as_ref().map(|x| x.indicator).unwrap_or('N');
        let xxx = self.subsequence_b1.field_32b.currency == "XXX"
            || self.subsequence_b2.field_33b.currency == "XXX";
        if !(f == 'Y' && xxx) {
            return Some(SwiftValidationError::business_error(
                "C87",
                "35C",
                vec!["17F".to_string(), "32B".to_string(), "33B".to_string()],
                "Field 35C is only allowed when field 17F is Y and the currency in field 32B or 33B is XXX",
                "In sequence B, field 35C may only be present if field 17F in sequence A is present and contains \"Y\" and the currency in either field 32B or field 33B in sequence B contains \"XXX\"",
            ));
        }
        None
    }

    /// T10: A maximum of two occurrences of field 14S is allowed.
    fn validate_t10_rate_sources(&self) -> Option<SwiftValidationError> {
        if self.field_14s.as_ref().map(|v| v.len()).unwrap_or(0) > 2 {
            return Some(SwiftValidationError::business_error(
                "T10",
                "14S",
                vec![],
                "A maximum of two occurrences of field 14S is allowed",
                "A maximum of two occurrences of this field is allowed (T10)",
            ));
        }
        None
    }

    /// D96: Field 16A must equal the number of repetitions in sequence D.
    fn validate_d96_settlement_count(&self) -> Option<SwiftValidationError> {
        let Some(seq_d) = &self.sequence_d else {
            return None;
        };
        if seq_d.field_16a.number != seq_d.settlements.len() as u32 {
            return Some(SwiftValidationError::business_error(
                "D96",
                "16A",
                vec!["17A".to_string()],
                "Field 16A must equal the number of repetitions within sequence D",
                "Number must equal the number of repetitions within sequence D (D96)",
            ));
        }
        None
    }

    /// T22: Field 22C four-digit reference code must match the code derived
    /// from field 36 exchange rate.
    fn validate_t22_common_reference_rate(&self) -> Option<SwiftValidationError> {
        let rate_str = format!("{}", self.field_36.rate).replace('.', ",");
        if !self.field_22c.verify_rate_code(&rate_str) {
            return Some(SwiftValidationError::business_error(
                "T22",
                "22C",
                vec!["36".to_string()],
                "Field 22C reference code does not match the code derived from field 36 exchange rate",
                "The four-digit number in field 22C must consist of the rightmost non-zero digit of field 36, preceded by the three digits to the left of it (T22)",
            ));
        }
        None
    }

    /// T49: In sequence C field 72, code must not be UTI, PUTI, USI or PUSI.
    fn validate_t49_field72_codes(&self) -> Option<SwiftValidationError> {
        let field_72 = self.sequence_c.as_ref()?.field_72.as_ref()?;
        for line in &field_72.information {
            for code in ["/UTI/", "/PUTI/", "/USI/", "/PUSI/"] {
                if line.starts_with(code) {
                    return Some(SwiftValidationError::business_error(
                        "T49",
                        "72",
                        vec![],
                        &format!("Field 72 must not use code {}", code),
                        "In sequence C field 72, code must not be UTI, PUTI, USI or PUSI (T49)",
                    ));
                }
            }
        }
        None
    }

    /// T70: In sequence C field 72, code must not be FIX, SETC, SRCE or VALD.
    fn validate_t70_field72_codes(&self) -> Option<SwiftValidationError> {
        let field_72 = self.sequence_c.as_ref()?.field_72.as_ref()?;
        for line in &field_72.information {
            for code in ["/FIX/", "/SETC/", "/SRCE/", "/VALD/"] {
                if line.starts_with(code) {
                    return Some(SwiftValidationError::business_error(
                        "T70",
                        "72",
                        vec![],
                        &format!("Field 72 must not use code {}", code),
                        "In sequence C field 72, code must not be FIX, SETC, SRCE or VALD (T70)",
                    ));
                }
            }
        }
        None
    }

    /// C08: Commodity codes XAU, XAG, XPD, XPT are not allowed in MT300
    /// currency/amount fields (32B, 33B, 71F, Seq D 32B).
    fn validate_c08_non_commodity_currencies(&self) -> Option<SwiftValidationError> {
        const FORBIDDEN: [&str; 4] = ["XAU", "XAG", "XPD", "XPT"];
        let mut checks: Vec<(&str, &str)> = vec![
            ("32B", &self.subsequence_b1.field_32b.currency),
            ("33B", &self.subsequence_b2.field_33b.currency),
        ];
        if let Some(ref seq_c) = self.sequence_c
            && let Some(ref f71f) = seq_c.field_71f
        {
            checks.push(("71F", &f71f.currency));
        }
        if let Some(ref seq_d) = self.sequence_d {
            for s in &seq_d.settlements {
                checks.push(("32B", &s.field_32b.currency));
            }
        }
        for (tag, ccy) in checks {
            if FORBIDDEN.contains(&ccy) {
                return Some(SwiftValidationError::business_error(
                    "C08",
                    tag,
                    vec![],
                    &format!("Commodity currency code {} is not allowed in MT300", ccy),
                    "The codes XAU, XAG, XPD and XPT are not allowed in MT300 currency fields (C08)",
                ));
            }
        }
        None
    }

    /// Main validation method - validates all network rules
    /// Returns array of validation errors, respects stop_on_first_error flag
    pub fn validate_network_rules(&self, stop_on_first_error: bool) -> Vec<SwiftValidationError> {
        let mut all_errors = Vec::new();

        let checks: [fn(&MT300) -> Option<SwiftValidationError>; 15] = [
            MT300::validate_c1_related_reference,
            MT300::validate_c2_broker_scope,
            MT300::validate_c3_split_settlement,
            MT300::validate_c4_mandatory_in_sequences,
            MT300::validate_c5_sequence_e_content,
            MT300::validate_c6_collateral_portfolio,
            MT300::validate_c7_ndf_indicator,
            MT300::validate_c8_ndf_fields,
            MT300::validate_c9_digital_token,
            MT300::validate_t10_rate_sources,
            MT300::validate_d96_settlement_count,
            MT300::validate_t22_common_reference_rate,
            MT300::validate_t49_field72_codes,
            MT300::validate_t70_field72_codes,
            MT300::validate_c08_non_commodity_currencies,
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

    /// Check if this is an NDF opening confirmation (17O = Y)
    pub fn is_ndf_opening(&self) -> bool {
        self.field_17o
            .as_ref()
            .map(|f| f.indicator == 'Y')
            .unwrap_or(false)
    }

    /// Check if this is an NDF valuation (fixing) confirmation (17O = N)
    pub fn is_ndf_valuation(&self) -> bool {
        self.field_17o
            .as_ref()
            .map(|f| f.indicator == 'N')
            .unwrap_or(false)
    }

    /// Check if this is a non-deliverable or cash-settled trade (17F = Y)
    pub fn is_non_deliverable(&self) -> bool {
        self.field_17f
            .as_ref()
            .map(|f| f.indicator == 'Y')
            .unwrap_or(false)
    }

    /// Check if this is a brokered confirmation (94A = BROK)
    pub fn is_brokered(&self) -> bool {
        self.field_94a
            .as_ref()
            .map(|f| f.scope == "BROK")
            .unwrap_or(false)
    }
}

impl crate::traits::SwiftMessageBody for MT300 {
    fn message_type() -> &'static str {
        "300"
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
        append_field(&mut result, &self.field_22c);
        append_optional_field(&mut result, &self.field_17t);
        append_optional_field(&mut result, &self.field_17u);
        append_optional_field(&mut result, &self.field_17i);
        append_field(&mut result, &self.field_82);
        append_field(&mut result, &self.field_87);
        append_optional_field(&mut result, &self.field_83);
        append_optional_field(&mut result, &self.field_77h);
        append_optional_field(&mut result, &self.field_77d);
        append_optional_field(&mut result, &self.field_14c);
        append_optional_field(&mut result, &self.field_17f);
        append_optional_field(&mut result, &self.field_17o);
        append_optional_field(&mut result, &self.field_32e);
        append_optional_field(&mut result, &self.field_30u);
        append_vec_field(&mut result, &self.field_14s);
        append_optional_field(&mut result, &self.field_26k);
        append_optional_field(&mut result, &self.field_21a);
        append_optional_field(&mut result, &self.field_14e);

        // Sequence B - Transaction Details
        append_field(&mut result, &self.field_15b);
        append_field(&mut result, &self.field_30t);
        append_field(&mut result, &self.field_30v);
        append_field(&mut result, &self.field_36);
        append_optional_field(&mut result, &self.field_39m);
        append_optional_field(&mut result, &self.field_35c);

        // Subsequence B1 - Amount Bought
        append_field(&mut result, &self.subsequence_b1.field_32b);
        append_optional_field(&mut result, &self.subsequence_b1.field_53);
        append_optional_field(&mut result, &self.subsequence_b1.field_56);
        append_field(&mut result, &self.subsequence_b1.field_57);

        // Subsequence B2 - Amount Sold
        append_field(&mut result, &self.subsequence_b2.field_33b);
        append_optional_field(&mut result, &self.subsequence_b2.field_53);
        append_optional_field(&mut result, &self.subsequence_b2.field_56);
        append_field(&mut result, &self.subsequence_b2.field_57);
        append_optional_field(&mut result, &self.subsequence_b2.field_58);

        // Sequence C - Optional General Information
        if let Some(ref seq_c) = self.sequence_c {
            append_field(&mut result, &seq_c.field_15c);
            append_optional_field(&mut result, &seq_c.field_29a);
            append_optional_field(&mut result, &seq_c.field_24d);
            append_optional_field(&mut result, &seq_c.field_84);
            append_optional_field(&mut result, &seq_c.field_85);
            append_optional_field(&mut result, &seq_c.field_88);
            append_optional_field(&mut result, &seq_c.field_71f);
            append_optional_field(&mut result, &seq_c.field_26h);
            append_optional_field(&mut result, &seq_c.field_21g);
            append_optional_field(&mut result, &seq_c.field_72);
        }

        // Sequence D - Split Settlement Details
        if let Some(ref seq_d) = self.sequence_d {
            append_field(&mut result, &seq_d.field_15d);
            for settlement in &seq_d.settlements {
                append_field(&mut result, &settlement.field_17a);
                append_field(&mut result, &settlement.field_32b);
                append_optional_field(&mut result, &settlement.field_53);
                append_optional_field(&mut result, &settlement.field_56);
                append_field(&mut result, &settlement.field_57);
                append_optional_field(&mut result, &settlement.field_58);
            }
            append_field(&mut result, &seq_d.field_16a);
        }

        // Sequence E - Reporting Information
        if let Some(ref seq_e) = self.sequence_e {
            append_field(&mut result, &seq_e.field_15e);
            for rp in &seq_e.reporting_parties {
                append_field(&mut result, &rp.field_22l);
                append_optional_field(&mut result, &rp.field_91);
                for uti in &rp.utis {
                    append_field(&mut result, &uti.field_22m);
                    append_field(&mut result, &uti.field_22n);
                    for prior in &uti.prior_utis {
                        append_field(&mut result, &prior.field_22p);
                        append_field(&mut result, &prior.field_22r);
                    }
                }
            }
            append_optional_field(&mut result, &seq_e.field_81);
            append_optional_field(&mut result, &seq_e.field_89);
            append_optional_field(&mut result, &seq_e.field_96);
            for id in &seq_e.field_22s {
                append_field(&mut result, id);
            }
            append_optional_field(&mut result, &seq_e.field_22t);
            append_optional_field(&mut result, &seq_e.field_17e);
            append_optional_field(&mut result, &seq_e.field_22u);
            append_optional_field(&mut result, &seq_e.field_35b);
            append_optional_field(&mut result, &seq_e.field_17h);
            append_optional_field(&mut result, &seq_e.field_17p);
            append_optional_field(&mut result, &seq_e.field_22v);
            append_optional_field(&mut result, &seq_e.field_98d);
            append_optional_field(&mut result, &seq_e.field_17w);
            append_optional_field(&mut result, &seq_e.field_22w);
            append_optional_field(&mut result, &seq_e.field_17y);
            append_optional_field(&mut result, &seq_e.field_17z);
            append_optional_field(&mut result, &seq_e.field_22q);
            append_optional_field(&mut result, &seq_e.field_17l);
            append_optional_field(&mut result, &seq_e.field_17m);
            append_optional_field(&mut result, &seq_e.field_17q);
            append_optional_field(&mut result, &seq_e.field_17s);
            append_optional_field(&mut result, &seq_e.field_17x);
            append_optional_field(&mut result, &seq_e.field_98g);
            append_optional_field(&mut result, &seq_e.field_98h);
            for commission in &seq_e.field_34c {
                append_field(&mut result, commission);
            }
            append_optional_field(&mut result, &seq_e.field_77a);
        }

        // Sequence F - Post-Trade Events
        if let Some(ref seq_f) = self.sequence_f {
            append_field(&mut result, &seq_f.field_15f);
            append_field(&mut result, &seq_f.field_21h);
            append_optional_field(&mut result, &seq_f.field_21f);
            append_optional_field(&mut result, &seq_f.field_30f);
            append_optional_field(&mut result, &seq_f.field_32h);
            append_optional_field(&mut result, &seq_f.field_33e);
        }

        finalize_mt_string(result, false)
    }

    fn validate_network_rules(&self, stop_on_first_error: bool) -> Vec<SwiftValidationError> {
        MT300::validate_network_rules(self, stop_on_first_error)
    }
}

// Unit tests use fixtures built from the official SR2023 MRG examples
// (Example 1a spot deal, Example 3 brokered deal, Example 4 split settlement,
// Example 5 NDF opening/valuation) plus MT300 usage-guideline NDF examples.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::{SwiftField, SwiftMessageBody};
    use chrono::Datelike;

    /// MRG Example 1a message 1: spot deal between two banks.
    const EXAMPLE_1A_SPOT: &str = concat!(
        ":15A:\r\n",
        ":20:REF1A\r\n",
        ":22A:NEWT\r\n",
        ":22C:ANYBBB4475SAVEZZ\r\n",
        ":82A:SAVECHZZ\r\n",
        ":87A:ANYBDEBB\r\n",
        ":15B:\r\n",
        ":30T:20160405\r\n",
        ":30V:20160407\r\n",
        ":36:1,4475\r\n",
        ":32B:GBP100000,00\r\n",
        ":57A:ACORGB22\r\n",
        ":33B:USD144750,00\r\n",
        ":57A:/3458245-223\r\n",
        "AGTBUS33\r\n",
    );

    /// MRG Example 3 message 1: brokered deal with sequence C.
    const EXAMPLE_3_BROKER: &str = concat!(
        ":15A:\r\n",
        ":20:BR9981\r\n",
        ":22A:NEWT\r\n",
        ":94A:BROK\r\n",
        ":22C:HBUTHH4431INSALO\r\n",
        ":82A:INSACOLO\r\n",
        ":87A:BANBCTLT\r\n",
        ":15B:\r\n",
        ":30T:20081009\r\n",
        ":30V:20081013\r\n",
        ":36:1,4431\r\n",
        ":32B:GBP10000000,\r\n",
        ":57A:MIDLGB22\r\n",
        ":33B:USD144310000,00\r\n",
        ":57A:CHASUS33\r\n",
        ":15C:\r\n",
        ":24D:BROK\r\n",
        ":88A:HBUTHKHH\r\n",
        ":71F:GBP200,\r\n",
    );

    /// MRG Example 4 message 1: forward deal with split settlement.
    const EXAMPLE_4_SPLIT: &str = concat!(
        ":15A:\r\n",
        ":20:REF1A\r\n",
        ":22A:NEWT\r\n",
        ":22C:BEBEBB2171CRESZZ\r\n",
        ":17U:Y\r\n",
        ":82A:CRESCHZZ\r\n",
        ":87A:BEBEDEBB\r\n",
        ":15B:\r\n",
        ":30T:20080124\r\n",
        ":30V:20080226\r\n",
        ":36:2,2171\r\n",
        ":32B:GBP100000,00\r\n",
        ":57A:MIDLGB22\r\n",
        ":33B:CAD221710,00\r\n",
        ":57J:/NOSI/NONE\r\n",
        ":15C:\r\n",
        ":24D:TELX\r\n",
        ":15D:\r\n",
        ":17A:N\r\n",
        ":32B:CAD100000,00\r\n",
        ":53A:BOFMCAM2\r\n",
        ":57A:NOSCCATTMTL\r\n",
        ":17A:N\r\n",
        ":32B:CAD121710,00\r\n",
        ":53A:BOFMCAM2\r\n",
        ":57A:ROYCCAT2MIC\r\n",
        ":16A:2\r\n",
    );

    /// MRG Example 5 message 1: NDF opening confirmation.
    const EXAMPLE_5_NDF_OPEN: &str = concat!(
        ":15A:\r\n",
        ":20:456\r\n",
        ":22A:NEWT\r\n",
        ":22C:BANA2L7181BIGCFF\r\n",
        ":82A:BIGCDEFF\r\n",
        ":87A:BANAGB2L\r\n",
        ":17F:Y\r\n",
        ":17O:Y\r\n",
        ":32E:USD\r\n",
        ":30U:20170116\r\n",
        ":14S:EMT00\r\n",
        ":15B:\r\n",
        ":30T:20161121\r\n",
        ":30V:20170118\r\n",
        ":36:0,27181\r\n",
        ":32B:USD27181000,\r\n",
        ":57A:BANDUS33\r\n",
        ":33B:BRL100000000,\r\n",
        ":57J:/NOSI/NDFS\r\n",
    );

    /// MRG Example 5 message 2: NDF valuation confirmation.
    const EXAMPLE_5_NDF_VALUATION: &str = concat!(
        ":15A:\r\n",
        ":20:789\r\n",
        ":22A:NEWT\r\n",
        ":22C:BANA2L8235BIGCFF\r\n",
        ":82A:BIGCDEFF\r\n",
        ":87A:BANAGB2L\r\n",
        ":17F:Y\r\n",
        ":17O:N\r\n",
        ":21A:456\r\n",
        ":15B:\r\n",
        ":30T:20170116\r\n",
        ":30V:20170118\r\n",
        ":36:0,28235\r\n",
        ":32B:BRL100000000,\r\n",
        ":57J:/NOSI/NDFS\r\n",
        ":33B:USD28235000,\r\n",
        ":53A:BANDUS33\r\n",
        ":57A:BANAUS33\r\n",
    );

    /// Usage-guidelines NDF opening with option J parties and 77H.
    const USAGE_NDF_OPEN: &str = concat!(
        ":15A:\r\n",
        ":20:656464\r\n",
        ":22A:NEWT\r\n",
        ":22C:CHAS335928GRIN2L\r\n",
        ":82A:GRINGB2L\r\n",
        ":87A:CHASUS33\r\n",
        ":83J:/NAME/GI00123\r\n",
        ":77H:ISDA\r\n",
        ":17F:Y\r\n",
        ":17O:Y\r\n",
        ":32E:USD\r\n",
        ":30U:20180116\r\n",
        ":14S:EMT00\r\n",
        ":15B:\r\n",
        ":30T:20171121\r\n",
        ":30V:20180118\r\n",
        ":36:0,285928\r\n",
        ":32B:USD285928,04\r\n",
        ":57A:SBOSGB2L\r\n",
        ":33B:BRL1000000,\r\n",
        ":57J:/NOSI/NDFS\r\n",
    );

    #[test]
    fn test_parse_example_1a_spot() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_1A_SPOT).unwrap();

        assert_eq!(mt300.field_20.reference, "REF1A");
        assert_eq!(mt300.field_22a.operation_type, "NEWT");
        assert!(mt300.field_21.is_none()); // NEWT: field 21 optional
        assert_eq!(mt300.field_22c.party_code_1, "ANYBBB");
        assert_eq!(mt300.field_22c.reference_code, "4475");
        assert_eq!(mt300.field_22c.party_code_2, "SAVEZZ");

        match &mt300.field_82 {
            Field82Party::A(a) => assert_eq!(a.bic, "SAVECHZZ"),
            _ => panic!("field 82a should be option A"),
        }

        assert_eq!(mt300.field_30t.trade_date.year(), 2016);
        assert_eq!(mt300.field_36.rate, 1.4475);
        assert_eq!(mt300.subsequence_b1.field_32b.currency, "GBP");
        assert_eq!(mt300.subsequence_b2.field_33b.currency, "USD");

        match &mt300.subsequence_b2.field_57 {
            Field57ReceivingAgentAJ::A(a) => {
                assert_eq!(a.bic, "AGTBUS33");
                assert!(a.party_identifier.is_some());
            }
            _ => panic!("B2 receiving agent should be option A"),
        }

        assert!(mt300.sequence_c.is_none());
        assert!(mt300.sequence_d.is_none());

        // No network validation errors expected
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_parse_example_3_broker() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_3_BROKER).unwrap();

        assert_eq!(mt300.field_94a.as_ref().unwrap().scope, "BROK");
        assert!(mt300.is_brokered());

        let seq_c = mt300.sequence_c.as_ref().unwrap();
        assert_eq!(seq_c.field_24d.as_ref().unwrap().method, "BROK");
        match &seq_c.field_88 {
            Some(Field88Broker::A(a)) => assert_eq!(a.bic, "HBUTHKHH"),
            _ => panic!("field 88a should be option A"),
        }
        assert_eq!(seq_c.field_71f.as_ref().unwrap().currency, "GBP");

        // C2 satisfied: BROK -> sequence C and 88a present
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_parse_example_4_split_settlement() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_4_SPLIT).unwrap();

        assert_eq!(mt300.field_17u.as_ref().unwrap().indicator, 'Y');

        let seq_d = mt300.sequence_d.as_ref().unwrap();
        assert_eq!(seq_d.settlements.len(), 2);
        assert_eq!(seq_d.field_16a.number, 2);

        // First repetition has option A delivery and receiving agents
        assert!(matches!(
            seq_d.settlements[0].field_53,
            Some(Field53DeliveryAgentADJ::A(_))
        ));
        // B2 receiving agent is option J with NOSI/NONE
        assert!(mt300.subsequence_b2.field_58.is_none());
        assert!(matches!(
            &mt300.subsequence_b2.field_57,
            Field57ReceivingAgentAJ::J(_)
        ));

        // D96 satisfied: 2 repetitions, 16A = 2
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_parse_example_5_ndf_open() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_5_NDF_OPEN).unwrap();

        assert!(mt300.is_non_deliverable());
        assert!(mt300.is_ndf_opening());
        assert_eq!(mt300.field_32e.as_ref().unwrap().currency, "USD");
        assert_eq!(
            mt300.field_30u.as_ref().unwrap().valuation_date.year(),
            2017
        );
        assert_eq!(mt300.field_14s.as_ref().unwrap()[0].rate_source, "EMT00");

        // C8 satisfied: 17O=Y with 32E/30U/14S present
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_parse_example_5_ndf_valuation() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_5_NDF_VALUATION).unwrap();

        assert!(mt300.is_ndf_valuation());
        assert_eq!(mt300.field_21a.as_ref().unwrap().reference, "456");
        // B1 receiving agent is option J (non-deliverable leg)
        assert!(matches!(
            &mt300.subsequence_b1.field_57,
            Field57ReceivingAgentAJ::J(_)
        ));
        // B2 has a delivery agent this time
        assert!(matches!(
            mt300.subsequence_b2.field_53,
            Some(Field53DeliveryAgentAJ::A(_))
        ));

        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_parse_usage_ndf_open() {
        let mt300 = MT300::parse_from_block4(USAGE_NDF_OPEN).unwrap();

        // 83J option J party
        match &mt300.field_83 {
            Some(Field83Party::J(j)) => {
                assert_eq!(j.value_for("NAME").as_deref(), Some("GI00123"));
            }
            _ => panic!("field 83a should be option J"),
        }

        // 77H with 4-char agreement code
        assert_eq!(mt300.field_77h.as_ref().unwrap().agreement_type, "ISDA");

        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_roundtrip_semantic() {
        for (name, fixture) in [
            ("1a", EXAMPLE_1A_SPOT),
            ("3", EXAMPLE_3_BROKER),
            ("4", EXAMPLE_4_SPLIT),
            ("5open", EXAMPLE_5_NDF_OPEN),
            ("5val", EXAMPLE_5_NDF_VALUATION),
            ("usage", USAGE_NDF_OPEN),
        ] {
            let parsed = MT300::parse_from_block4(fixture)
                .unwrap_or_else(|e| panic!("{}: parse failed: {}", name, e));
            let mt_string = parsed.to_mt_string();
            let reparsed = MT300::parse_from_block4(&mt_string)
                .unwrap_or_else(|e| panic!("{}: reparse failed: {}\n{}", name, e, mt_string));
            assert_eq!(parsed, reparsed, "{}: semantic roundtrip mismatch", name);
            assert!(
                reparsed.validate_network_rules(false).is_empty(),
                "{}: validation failed after roundtrip",
                name
            );
        }
    }

    #[test]
    fn test_c1_related_reference_missing_for_amnd() {
        let mut mt300 = MT300::parse_from_block4(EXAMPLE_1A_SPOT).unwrap();
        mt300.field_22a = Field22A::parse("AMND").unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D70"));
    }

    #[test]
    fn test_c2_brok_without_sequence_c() {
        // Remove sequence C from the broker example
        let block4 = EXAMPLE_3_BROKER
            .replace(":15C:\r\n", "")
            .replace(":24D:BROK\r\n", "")
            .replace(":88A:HBUTHKHH\r\n", "")
            .replace(":71F:GBP200,\r\n", "");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D74"));

        // 71F with BILA scope is not allowed
        let block4_71f =
            EXAMPLE_1A_SPOT.replace("AGTBUS33\r\n", "AGTBUS33\r\n:15C:\r\n:71F:GBP200,\r\n");
        let mt300 = MT300::parse_from_block4(&block4_71f).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D74"));
    }

    #[test]
    fn test_c3_split_settlement_rules() {
        // 17U=Y without sequence D
        let block4 = EXAMPLE_1A_SPOT.replace(
            ":22C:ANYBBB4475SAVEZZ\r\n",
            ":22C:ANYBBB4475SAVEZZ\r\n:17U:Y\r\n",
        );
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D76"));

        // Sequence D without 17U=Y
        let block4 = EXAMPLE_4_SPLIT.replace(":17U:Y\r\n", "");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D76"));
    }

    #[test]
    fn test_c5_empty_sequence_e() {
        let block4 = EXAMPLE_1A_SPOT.replace("AGTBUS33\r\n", "AGTBUS33\r\n:15E:\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C98"));
    }

    #[test]
    fn test_c6_collateral_portfolio() {
        let block4 = EXAMPLE_1A_SPOT.replace(
            "AGTBUS33\r\n",
            "AGTBUS33\r\n:15E:\r\n:22L:CFTC\r\n:17Z:Y\r\n",
        );
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C56"));
    }

    #[test]
    fn test_c7_ndf_indicator_rules() {
        // 17F=Y without 17O
        let block4 = EXAMPLE_1A_SPOT.replace(":87A:ANYBDEBB\r\n", ":87A:ANYBDEBB\r\n:17F:Y\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));

        // 17O without 17F=Y
        let block4 = EXAMPLE_1A_SPOT.replace(":87A:ANYBDEBB\r\n", ":87A:ANYBDEBB\r\n:17O:Y\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));
    }

    #[test]
    fn test_c8_ndf_field_rules() {
        // 17O=Y missing 32E/30U/14S
        let block4 =
            EXAMPLE_1A_SPOT.replace(":87A:ANYBDEBB\r\n", ":87A:ANYBDEBB\r\n:17F:Y\r\n:17O:Y\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));

        // 17O=Y with 21A is not allowed
        let block4 = EXAMPLE_5_NDF_OPEN.replace(":14S:EMT00\r\n", ":14S:EMT00\r\n:21A:999\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));

        // 17O=N without 21A
        let block4 = EXAMPLE_5_NDF_OPEN.replace(":17O:Y\r\n", ":17O:N\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));
    }

    #[test]
    fn test_c9_digital_token_rules() {
        // 35C without 17F=Y
        let block4 = EXAMPLE_1A_SPOT.replace(":36:1,4475\r\n", ":36:1,4475\r\n:35C:BTCEUR28X\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "C87"));

        // 35C with 17F=Y and XXX currency is allowed
        let block4 = EXAMPLE_1A_SPOT
            .replace(
                ":87A:ANYBDEBB\r\n",
                ":87A:ANYBDEBB\r\n:17F:Y\r\n:17O:N\r\n:21A:456\r\n",
            )
            .replace(":32B:GBP100000,00\r\n", ":32B:XXX100000,00\r\n")
            .replace(":36:1,4475\r\n", ":36:1,4475\r\n:35C:BTCEUR28X\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_t10_max_two_rate_sources() {
        let block4 = EXAMPLE_5_NDF_OPEN.replace(
            ":14S:EMT00\r\n",
            ":14S:EMT00\r\n:14S:GBP03\r\n:14S:USD01\r\n",
        );
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "T10"));

        // Two occurrences are fine (EMTA cross-rate pattern)
        let block4 = EXAMPLE_5_NDF_OPEN.replace(":14S:EMT00\r\n", ":14S:EMT00\r\n:14S:GBP03\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_d96_settlement_count() {
        let block4 = EXAMPLE_4_SPLIT.replace(":16A:2\r\n", ":16A:3\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        let errors = mt300.validate_network_rules(false);
        assert!(errors.iter().any(|e| e.code() == "D96"));
    }

    #[test]
    fn test_22c_rate_code_verification() {
        // T22: reference code derived from the field 36 rate
        let mt300 = MT300::parse_from_block4(EXAMPLE_1A_SPOT).unwrap();
        assert!(mt300.field_22c.verify_rate_code("1,4475"));

        let mt300 = MT300::parse_from_block4(EXAMPLE_4_SPLIT).unwrap();
        assert!(mt300.field_22c.verify_rate_code("2,2171"));

        let mt300 = MT300::parse_from_block4(USAGE_NDF_OPEN).unwrap();
        assert!(mt300.field_22c.verify_rate_code("0,285928"));
    }

    #[test]
    fn test_swift_message_body_trait() {
        assert_eq!(MT300::message_type(), "300");

        let parsed = <MT300 as SwiftMessageBody>::parse_from_block4(EXAMPLE_1A_SPOT).unwrap();
        let mt_string = parsed.to_mt_string();
        assert!(mt_string.starts_with(":15A:"));
        assert!(mt_string.contains(":22C:ANYBBB4475SAVEZZ"));

        let reparsed = <MT300 as SwiftMessageBody>::parse_from_block4(&mt_string).unwrap();
        assert_eq!(parsed, reparsed);
    }

    #[test]
    fn test_sequence_e_reporting_fields() {
        // Sequence E with UTI and prior UTI subsequences + main fields
        let block4 = EXAMPLE_1A_SPOT.replace(
            "AGTBUS33\r\n",
            concat!(
                "AGTBUS33\r\n",
                ":15E:\r\n",
                ":22L:CFTC\r\n",
                ":91A:REPGUS33\r\n",
                ":22M:549300MRK1\r\n",
                ":22N:8YCMW4Q668\r\n",
                ":22P:BGXS5YCH73QSCWDVEF\r\n",
                ":22R:0Y05MIXR10\r\n",
                ":22L:ESMA\r\n",
                ":22M:002345XVK4\r\n",
                ":22N:3YABC4Y561\r\n",
                ":81A:CCPGUS33\r\n",
                ":22U:FXSPOT\r\n",
                ":98D:20160405103215\r\n",
                ":34C:CHAR/GBP200,\r\n",
                ":77A:/CFTC/Additional info\r\n",
            ),
        );
        let mt300 = MT300::parse_from_block4(&block4).unwrap();

        let seq_e = mt300.sequence_e.as_ref().unwrap();
        assert_eq!(seq_e.reporting_parties.len(), 2);
        assert_eq!(seq_e.reporting_parties[0].field_22l.jurisdiction, "CFTC");
        assert!(matches!(
            seq_e.reporting_parties[0].field_91,
            Some(Field91ReportingParty::A(_))
        ));
        assert_eq!(seq_e.reporting_parties[0].utis.len(), 1);
        assert_eq!(seq_e.reporting_parties[0].utis[0].prior_utis.len(), 1);
        assert_eq!(seq_e.reporting_parties[1].field_22l.jurisdiction, "ESMA");
        assert!(seq_e.reporting_parties[1].field_91.is_none());

        assert!(matches!(seq_e.field_81, Some(Field81CCP::A(_))));
        assert_eq!(seq_e.field_22u.as_ref().unwrap().product, "FXSPOT");
        assert_eq!(seq_e.field_98d.as_ref().unwrap().timestamp.time, "103215");
        assert_eq!(seq_e.field_34c.len(), 1);
        assert!(seq_e.field_77a.is_some());

        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_sequence_f_post_trade_events() {
        let block4 = EXAMPLE_1A_SPOT.replace(
            "AGTBUS33\r\n",
            concat!(
                "AGTBUS33\r\n",
                ":15F:\r\n",
                ":21H:ROLL/789\r\n",
                ":21F:LIABILITY1\r\n",
                ":30F:20170120\r\n",
                ":32H:USD1234,56\r\n",
                ":33E:USD500000,\r\n",
            ),
        );
        let mt300 = MT300::parse_from_block4(&block4).unwrap();

        let seq_f = mt300.sequence_f.as_ref().unwrap();
        assert_eq!(seq_f.field_21h.event_type, "ROLL");
        assert_eq!(seq_f.field_21h.reference, "789");
        assert_eq!(seq_f.field_21f.as_ref().unwrap().reference, "LIABILITY1");
        assert_eq!(
            seq_f.field_30f.as_ref().unwrap().settlement_date.year(),
            2017
        );
        assert!(!seq_f.field_32h.as_ref().unwrap().negative);
        assert!(seq_f.field_33e.is_some());

        assert!(mt300.validate_network_rules(false).is_empty());
    }

    #[test]
    fn test_field_level_format_rejections() {
        // Invalid 22C structure
        let block4 = EXAMPLE_1A_SPOT.replace(":22C:ANYBBB4475SAVEZZ", ":22C:ANYBBB447ZSAVEZZ");
        assert!(MT300::parse_from_block4(&block4).is_err());

        // T96: codes not in alphabetical order
        let block4 = EXAMPLE_1A_SPOT.replace(":22C:ANYBBB4475SAVEZZ", ":22C:SAVEZZ4475ANYBBB");
        assert!(MT300::parse_from_block4(&block4).is_err());

        // Invalid 94A code
        let block4 = EXAMPLE_1A_SPOT.replace(":22A:NEWT", ":22A:NEWT\r\n:94A:ANDF");
        assert!(MT300::parse_from_block4(&block4).is_err());

        // 82D not allowed (A/J only)
        let block4 = EXAMPLE_1A_SPOT.replace(":82A:SAVECHZZ", ":82D:SAVE BANK\nZURICH");
        assert!(MT300::parse_from_block4(&block4).is_err());

        // 8!n date required (30T with 6!n fails)
        let block4 = EXAMPLE_1A_SPOT.replace(":30T:20160405", ":30T:160405");
        assert!(MT300::parse_from_block4(&block4).is_err());
    }

    #[test]
    fn test_json_serialization() {
        let mt300 = MT300::parse_from_block4(EXAMPLE_5_NDF_OPEN).unwrap();
        let json = serde_json::to_string(&mt300).unwrap();
        assert!(!json.contains("\"mt_type\""));
        let back: MT300 = serde_json::from_str(&json).unwrap();
        assert_eq!(mt300, back);
    }

    #[test]
    fn test_t22_t49_t70_c08_network_rules() {
        // T22: 22C rate code mismatch against field 36
        let block4 = EXAMPLE_1A_SPOT.replace(":22C:ANYBBB4475SAVEZZ", ":22C:ANYBBB9999SAVEZZ");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        assert!(
            mt300
                .validate_network_rules(false)
                .iter()
                .any(|e| e.code() == "T22")
        );

        // T49: forbidden /UTI/ code in sequence C field 72
        let block4 =
            EXAMPLE_3_BROKER.replace(":71F:GBP200,\r\n", ":71F:GBP200,\r\n:72:/UTI/12345\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        assert!(
            mt300
                .validate_network_rules(false)
                .iter()
                .any(|e| e.code() == "T49")
        );

        // T70: forbidden /FIX/ code in sequence C field 72
        let block4 =
            EXAMPLE_3_BROKER.replace(":71F:GBP200,\r\n", ":71F:GBP200,\r\n:72:/FIX/SOURCE\r\n");
        let mt300 = MT300::parse_from_block4(&block4).unwrap();
        assert!(
            mt300
                .validate_network_rules(false)
                .iter()
                .any(|e| e.code() == "T70")
        );

        // C08: commodity currency XAU forbidden in 32B
        let mut mt300 = MT300::parse_from_block4(EXAMPLE_1A_SPOT).unwrap();
        mt300.subsequence_b1.field_32b.currency = "XAU".to_string();
        assert!(
            mt300
                .validate_network_rules(false)
                .iter()
                .any(|e| e.code() == "C08")
        );
    }

    #[test]
    fn test_mega_mt300_all_sequences_and_edge_cases() {
        let mega = concat!(
            ":15A:\r\n",
            ":20:MEGA300REF1\r\n",
            ":21:ORIGREF123\r\n",
            ":22A:AMND\r\n",
            ":94A:BROK\r\n",
            ":22C:ANYBBB4475SAVEZZ\r\n",
            ":17T:N\r\n",
            ":17U:Y\r\n",
            ":17I:Y\r\n",
            ":82A:SAVECHZZ\r\n",
            ":87A:ANYBDEBB\r\n",
            ":83J:/SVBY/PTYA\r\n",
            "/NAME/FUND ONE\r\n",
            ":77H:ISDA/20200101//2020\r\n",
            ":77D:ADDITIONAL TERMS LINE 1\r\n",
            ":14C:1998\r\n",
            ":17F:Y\r\n",
            ":17O:Y\r\n",
            ":32E:USD\r\n",
            ":30U:20260715\r\n",
            ":14S:GBP3\r\n",
            ":14S:GBP03/1614/LDN2\r\n",
            ":26K:ISDA\r\n",
            ":14E:CLSSESSION1\r\n",
            ":15B:\r\n",
            ":30T:20260701\r\n",
            ":30V:20260717\r\n",
            ":36:1,4475\r\n",
            ":39M:US\r\n",
            ":35C:4H95J0R2X/BITCOIN\r\n",
            ":32B:XXX100000,00\r\n",
            ":53A:SAVECHZZ\r\n",
            ":56A:INTRGB2L\r\n",
            ":57A:ACORGB22\r\n",
            ":33B:USD144750,00\r\n",
            ":53J:/ABIC/ANYBDEBB/NAME/ANY BANK\r\n",
            ":56J:/NAME/INTERMEDIARY BANK\r\n",
            ":57A:/3458245-223\r\n",
            "AGTBUS33\r\n",
            ":58A:BENEUS33\r\n",
            ":15C:\r\n",
            ":29A:/NAME/JOHN DOE\r\n",
            ":24D:BROK/VOICE\r\n",
            ":84B:/12345\r\n",
            "ZURICH\r\n",
            ":85D:ANY BANK BERLIN\r\n",
            ":88J:/ABIC/HBUTHKHH/NAME/HARLOW BUTLER\r\n",
            ":71F:GBP200,\r\n",
            ":26H:CPTYREF123\r\n",
            ":21G:BROKREF456\r\n",
            ":72:/TIME/1430\r\n",
            ":15D:\r\n",
            ":17A:N\r\n",
            ":32B:USD100000,00\r\n",
            ":53A:BOFMCAM2\r\n",
            ":56D:INTER BANK\r\n",
            ":57A:NOSCCATTMTL\r\n",
            ":58D:BENEFICIARY BANK\r\n",
            ":17A:N\r\n",
            ":32B:USD44750,00\r\n",
            ":57J:/SSIS/\r\n",
            ":16A:2\r\n",
            ":15E:\r\n",
            ":22L:CFTC\r\n",
            ":91A:REPGUS33\r\n",
            ":22M:549300MRK1\r\n",
            ":22N:8YCMW4Q668\r\n",
            ":22P:BGXS5YCH73QSCWDVEF\r\n",
            ":22R:0Y05MIXR10\r\n",
            ":81A:CCPGUS33\r\n",
            ":89J:/NAME/CLEARING BROKER J\r\n",
            ":96A:EXCPUS33\r\n",
            ":22S:P/BROKER123\r\n",
            ":22S:C/CLIENT456\r\n",
            ":22T:CCPPRODUCT1\r\n",
            ":17E:Y\r\n",
            ":22U:FXNDFO\r\n",
            ":35B:ISIN US0378331005\r\n",
            "FX NDF INSTRUMENT\r\n",
            ":17H:U\r\n",
            ":17P:F\r\n",
            ":22V:XNYS\r\n",
            ":98D:20260701103215,12/N0530\r\n",
            ":17W:Y\r\n",
            ":22W:SWAPLINK123\r\n",
            ":17Y:F\r\n",
            ":17Z:Y\r\n",
            ":22Q:PORTFOLIO1\r\n",
            ":17L:N\r\n",
            ":17M:C\r\n",
            ":17Q:N\r\n",
            ":17S:N\r\n",
            ":17X:N\r\n",
            ":98G:20260701103500,5/01\r\n",
            ":98H:103600,123\r\n",
            ":34C:CHAR/NOK200,00\r\n",
            ":34C:EXEC/NPCT5,\r\n",
            ":77A:/CFTC/Additional info\r\n",
            ":15F:\r\n",
            ":21H:ROLL/789\r\n",
            ":21F:LIABILITY1\r\n",
            ":30F:20260720\r\n",
            ":32H:NOK1234,56\r\n",
            ":33E:USD500000,\r\n",
        );

        let parsed = MT300::parse_from_block4(mega).unwrap();
        assert!(parsed.validate_network_rules(false).is_empty());

        // Round-trip MT string
        let serialized = parsed.to_mt_string();
        let reparsed = MT300::parse_from_block4(&serialized).unwrap();
        assert_eq!(parsed, reparsed);

        // Round-trip JSON (verifies 88J vs 89J do not collide!)
        let json = serde_json::to_string(&parsed).unwrap();
        assert!(json.contains("\"88J\""));
        assert!(json.contains("\"89J\""));
        let from_json: MT300 = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, from_json);
    }
}
