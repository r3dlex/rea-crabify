//! Unit receipt types, canonical JSON and the verdict policy.
//!
//! The reviewed contract lives in `docs/spec/unit-receipt.v1.schema.json`;
//! [`generate_schema`] derives the machine schema from the Rust types.

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as _;

/// Schema identifier for the v1 unit receipt.
pub const SCHEMA_ID: &str = "crabify.unit-receipt/1";

/// Errors returned while validating, canonicalising or verifying a receipt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The detached sha256 does not match the receipt bytes.
    DigestMismatch,
    /// The receipt does not satisfy the reviewed schema contract.
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DigestMismatch => formatter.write_str("receipt digest mismatch"),
            Self::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn present_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_timestamp(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20 {
        return false;
    }
    let digits = |range: std::ops::Range<usize>| {
        range.clone().count() == range.end - range.start
            && bytes[range].iter().all(u8::is_ascii_digit)
    };
    if !digits(0..4)
        || bytes[4] != b'-'
        || !digits(5..7)
        || bytes[7] != b'-'
        || !digits(8..10)
        || bytes[10] != b'T'
        || !digits(11..13)
        || bytes[13] != b':'
        || !digits(14..16)
        || bytes[16] != b':'
        || !digits(17..19)
    {
        return false;
    }
    let mut rest = &bytes[19..];
    if rest.first() == Some(&b'.') {
        rest = &rest[1..];
        let count = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if count == 0 {
            return false;
        }
        rest = &rest[count..];
    }
    match rest {
        [b'Z'] => true,
        [sign, hour_tens, hour_ones, b':', minute_tens, minute_ones]
            if (*sign == b'+' || *sign == b'-')
                && hour_tens.is_ascii_digit()
                && hour_ones.is_ascii_digit()
                && minute_tens.is_ascii_digit()
                && minute_ones.is_ascii_digit() =>
        {
            true
        }
        _ => false,
    }
}

/// Whether `value` is a valid receipt unit identifier.
#[must_use]
pub fn is_valid_unit_id(value: &str) -> bool {
    let mut bytes = value.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    value.len() <= 64
        && (first.is_ascii_lowercase() || first.is_ascii_digit())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn is_requirement_id(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("REQ-") else {
        return false;
    };
    rest.len() >= 3 && rest.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_gate_id(value: &str) -> bool {
    let Some((prefix, suffix)) = value.split_once(' ') else {
        return false;
    };
    let Some(number) = prefix.strip_prefix('V') else {
        return false;
    };
    !number.is_empty()
        && number.bytes().all(|byte| byte.is_ascii_digit())
        && !suffix.is_empty()
        && suffix
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
}

fn check_sha256(field: &str, value: &str) -> Result<(), Error> {
    if is_sha256(value) {
        Ok(())
    } else {
        Err(invalid(format!("{field} must be 64 lowercase hex digits")))
    }
}

fn check_timestamp(field: &str, value: &str) -> Result<(), Error> {
    if is_timestamp(value) {
        Ok(())
    } else {
        Err(invalid(format!(
            "{field} must be an RFC 3339 timestamp with an offset"
        )))
    }
}

/// Canonical JSON serialisation: recursively sorted object keys and no
/// insignificant whitespace.
///
/// # Errors
/// Returns [`Error::Invalid`] if the receipt cannot be serialised as JSON.
#[must_use = "the canonical JSON result should be checked"]
pub fn to_canonical_json(receipt: &UnitReceipt) -> Result<String, Error> {
    let value = serde_json::to_value(receipt)
        .map_err(|error| invalid(format!("cannot serialise receipt: {error}")))?;
    let sorted = sort_json(value);
    serde_json::to_string(&sorted)
        .map_err(|error| invalid(format!("cannot encode receipt: {error}")))
}

fn sort_json(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<(String, serde_json::Value)> = map.into_iter().collect();
            entries.sort_by(|left, right| left.0.cmp(&right.0));
            let mut sorted = serde_json::Map::new();
            for (key, child) in entries {
                sorted.insert(key, sort_json(child));
            }
            serde_json::Value::Object(sorted)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sort_json).collect())
        }
        other => other,
    }
}

/// Lowercase hex sha256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

/// Verify a receipt's detached sha256, schema and canonical encoding.
///
/// # Errors
/// Returns [`Error::DigestMismatch`] when `sha256_text` is malformed or does
/// not match `receipt_bytes`, and [`Error::Invalid`] when the bytes are not a
/// valid, canonical receipt.
pub fn verify_receipt(receipt_bytes: &[u8], sha256_text: &str) -> Result<UnitReceipt, Error> {
    let expected = sha256_text.trim();
    if !is_sha256(expected) || sha256_hex(receipt_bytes) != expected {
        return Err(Error::DigestMismatch);
    }
    let text = std::str::from_utf8(receipt_bytes)
        .map_err(|error| invalid(format!("receipt is not UTF-8: {error}")))?;
    let receipt: UnitReceipt =
        serde_json::from_str(text).map_err(|error| invalid(format!("invalid receipt: {error}")))?;
    if to_canonical_json(&receipt)? != text {
        return Err(invalid("receipt is not canonical JSON"));
    }
    Ok(receipt)
}

/// Original input kind recorded on a receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum InputKind {
    /// Source tree input.
    #[serde(rename = "source")]
    Source,
    /// Executable or library input.
    #[serde(rename = "binary")]
    Binary,
    /// Written specification input.
    #[serde(rename = "spec")]
    Spec,
}

/// Lawful-use basis recorded for the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Basis {
    /// The user's own code.
    #[serde(rename = "own-code")]
    OwnCode,
    /// Licensed input.
    #[serde(rename = "licensed")]
    Licensed,
    /// Open-source input under its licence.
    #[serde(rename = "open-source")]
    OpenSource,
    /// Interoperability analysis.
    #[serde(rename = "interoperability")]
    Interoperability,
    /// Research use.
    #[serde(rename = "research")]
    Research,
    /// Another lawful basis.
    #[serde(rename = "other")]
    Other,
}

/// Source of an evidence reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EvidenceSource {
    /// Evidence fetched from rea.
    #[serde(rename = "rea")]
    Rea,
    /// Scenario captured by crabify.
    #[serde(rename = "crabify-capture")]
    CrabifyCapture,
    /// Requirement or section in the approved spec.
    #[serde(rename = "spec")]
    Spec,
}

/// Translation stage that produced the receipt's Rust code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum StageName {
    /// Faithful stage.
    #[serde(rename = "faithful")]
    Faithful,
    /// Idiomatic stage.
    #[serde(rename = "idiomatic")]
    Idiomatic,
}

/// Strategy used by a translation stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Strategy {
    /// `c2rust` transpilation.
    #[serde(rename = "c2rust")]
    C2rust,
    /// Agent-written Rust.
    #[serde(rename = "agent")]
    Agent,
    /// Rust driven by the approved specification.
    #[serde(rename = "spec-driven")]
    SpecDriven,
}

/// Harness that executed an agent translation stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Harness {
    /// Claude Code.
    #[serde(rename = "claude-code")]
    ClaudeCode,
    /// Codex.
    #[serde(rename = "codex")]
    Codex,
    /// Antigravity.
    #[serde(rename = "antigravity")]
    Antigravity,
    /// `OpenCode`.
    #[serde(rename = "opencode")]
    Opencode,
    /// Grok Build.
    #[serde(rename = "grok-build")]
    GrokBuild,
    /// Another harness.
    #[serde(rename = "other")]
    Other,
}

/// Status of one verification gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum GateStatus {
    /// The gate ran and passed.
    #[serde(rename = "pass")]
    Pass,
    /// The gate ran and failed.
    #[serde(rename = "fail")]
    Fail,
    /// The gate does not apply.
    #[serde(rename = "n/a")]
    Na,
    /// The gate could not run because a tool was missing.
    #[serde(rename = "unarmed")]
    Unarmed,
}

/// Fuzz engine used for a differential fuzz run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum FuzzEngine {
    /// `cargo-fuzz` / libFuzzer.
    #[serde(rename = "libfuzzer")]
    Libfuzzer,
    /// AFL.
    #[serde(rename = "afl")]
    Afl,
    /// Bolero.
    #[serde(rename = "bolero")]
    Bolero,
}

/// Sandbox mode used for capture and replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Sandbox {
    /// Network and process namespaces were available.
    #[serde(rename = "namespaced")]
    Namespaced,
    /// Only degraded sandboxing was available.
    #[serde(rename = "degraded")]
    Degraded,
    /// Only resource limits were available.
    #[serde(rename = "rlimits-only")]
    RlimitsOnly,
}

/// Final verdict recorded on a receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Verdict {
    /// All required gates passed.
    #[serde(rename = "pass")]
    Pass,
    /// A gate failed or a required gate was unarmed.
    #[serde(rename = "fail")]
    Fail,
}

/// Unit identity and approved requirements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    /// Stable unit identifier.
    #[schemars(regex(pattern = "^[a-z0-9][a-z0-9-]{0,63}$"))]
    pub id: String,
    /// Human-readable unit title.
    pub title: String,
    /// Approved requirement ids owned by the unit.
    #[schemars(length(min = 1))]
    pub requirements: Vec<String>,
}

/// Original input identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Original {
    /// Input kind.
    pub kind: InputKind,
    /// Input path relative to the project or absolute.
    pub path: String,
    /// Sha256 of the input.
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub sha256: String,
    /// SPDX expression or `unknown`.
    pub licence: String,
    /// Optional build command.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub build_cmd: Option<String>,
    /// Optional run command.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub run_cmd: Option<String>,
}

/// Authorisation basis and statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Authorisation {
    /// Lawful-use basis.
    pub basis: Basis,
    /// Human statement of the basis.
    #[schemars(length(min = 1))]
    pub statement: String,
    /// Who or what recorded the authorisation.
    #[schemars(length(min = 1))]
    pub recorded_by: String,
}

/// Reference to evidence used by the unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// Evidence source.
    pub source: EvidenceSource,
    /// rea evidence id, scenario id or spec section id.
    pub id: String,
    /// Sha256 digest of the evidence bundle.
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub digest: String,
    /// Tool that produced the evidence.
    pub tool: String,
    /// Tool version.
    pub tool_version: String,
}

/// Human approval of the exact specification hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    /// Named human who approved the spec.
    #[schemars(length(min = 1))]
    pub by: String,
    /// RFC 3339 timestamp with offset.
    #[schemars(regex(
        pattern = "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}(\\.\\d+)?(Z|[+-]\\d{2}:\\d{2})$"
    ))]
    pub at: String,
    /// Approval statement.
    pub statement: String,
}

/// Approved specification identity and approval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Sha256 of the approved requirements file.
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub sha256: String,
    /// Human approval record.
    pub approval: Approval,
}

/// One translation stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    /// Stage name.
    pub stage: StageName,
    /// Translation strategy.
    pub strategy: Strategy,
    /// Tool that performed the stage.
    pub tool: String,
    /// Tool version.
    pub tool_version: String,
    /// Optional model identifier.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub model: Option<String>,
    /// Optional harness identifier.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub harness: Option<Harness>,
    /// Sha256 of the stage output.
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub output_sha256: String,
}

/// Translation history for a unit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Translation {
    /// One or more translation stages.
    #[schemars(length(min = 1))]
    pub stages: Vec<Stage>,
}

/// One verification gate result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    /// Gate id, for example `V4 differential-replay`.
    #[schemars(regex(pattern = "^V\\d+ [a-z-]+$"))]
    pub gate: String,
    /// Gate status.
    pub status: GateStatus,
    /// Explanation for `n/a` or `unarmed`; required when the status is `unarmed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Optional duration in milliseconds.
    #[serde(rename = "durationMs", skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Optional structured details.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<BTreeMap<String, serde_json::Value>>,
}

impl<'de> Deserialize<'de> for Gate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawGate {
            gate: String,
            status: GateStatus,
            #[serde(default, deserialize_with = "present_option")]
            reason: Option<String>,
            #[serde(rename = "durationMs", default, deserialize_with = "present_option")]
            duration_ms: Option<u64>,
            #[serde(default, deserialize_with = "present_option")]
            details: Option<BTreeMap<String, serde_json::Value>>,
        }
        let raw = RawGate::deserialize(deserializer)?;
        if raw.status == GateStatus::Unarmed && raw.reason.is_none() {
            return Err(D::Error::custom("unarmed gate requires a reason"));
        }
        Ok(Self {
            gate: raw.gate,
            status: raw.status,
            reason: raw.reason,
            duration_ms: raw.duration_ms,
            details: raw.details,
        })
    }
}

/// Scenario replay counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scenarios {
    /// Total recorded scenarios.
    pub total: u64,
    /// Scenarios whose replay matched.
    pub passed: u64,
}

/// Property-test summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Proptest {
    /// Number of generated cases.
    pub cases: u64,
    /// Recorded random seed.
    pub seed: String,
}

/// Differential fuzz summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fuzz {
    /// Fuzz engine.
    pub engine: FuzzEngine,
    /// Number of iterations.
    pub iterations: u64,
    /// Duration in seconds.
    #[serde(rename = "duration_s")]
    pub duration_s: f64,
    /// Observed divergences.
    pub divergences: u64,
    /// Optional corpus digest.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub corpus_digest: Option<String>,
}

/// Unsafe code counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnsafeCounts {
    /// Baseline unsafe count.
    pub baseline: u64,
    /// Current unsafe count.
    pub current: u64,
}

/// Verification summary for a unit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Verification {
    /// Scenario replay counts.
    pub scenarios: Scenarios,
    /// Optional property-test summary.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub proptest: Option<Proptest>,
    /// Optional fuzz summary.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub fuzz: Option<Fuzz>,
    /// Unsafe code counts.
    #[serde(rename = "unsafe")]
    pub unsafe_counts: UnsafeCounts,
    /// Optional sandbox mode.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub sandbox: Option<Sandbox>,
}

/// Rust unit identity and digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RustUnit {
    /// Crate name.
    #[serde(rename = "crate")]
    pub krate: String,
    /// Crate version.
    pub version: String,
    /// Sha256 of the unit's Rust sources.
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub digest: String,
    /// Toolchain identifier.
    pub toolchain: String,
}

/// Optional superman receipt reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Superman {
    /// Sha256 of the superman PR receipt.
    #[serde(rename = "receipt_sha256")]
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub receipt_sha256: String,
    /// Optional pull-request reference.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub pr: Option<String>,
}

/// Optional FFI strangler record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ffi {
    /// Whether any unit was swapped through the FFI boundary.
    pub swapped: bool,
    /// Optional swapped symbols.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_option"
    )]
    pub symbols: Option<Vec<String>>,
}

/// One converted unit receipt (`crabify.unit-receipt/1`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UnitReceipt {
    /// Schema identifier; must be `crabify.unit-receipt/1`.
    #[schemars(extend("const" = "crabify.unit-receipt/1"))]
    pub schema: String,
    /// Unit identity.
    pub unit: Unit,
    /// Original input identity.
    pub original: Original,
    /// Lawful-use authorisation.
    pub authorisation: Authorisation,
    /// Evidence references.
    pub evidence: Vec<Evidence>,
    /// Approved specification.
    pub spec: Spec,
    /// Translation history.
    pub translation: Translation,
    /// Gate results.
    #[schemars(length(min = 1))]
    pub gates: Vec<Gate>,
    /// Verification counts.
    pub verification: Verification,
    /// Rust unit identity.
    pub rust: RustUnit,
    /// What was not tested.
    pub limitations: Vec<String>,
    /// Final verdict.
    pub verdict: Verdict,
    /// RFC 3339 creation timestamp with offset.
    #[serde(rename = "createdAt")]
    #[schemars(regex(
        pattern = "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}(\\.\\d+)?(Z|[+-]\\d{2}:\\d{2})$"
    ))]
    pub created_at: String,
    /// Optional superman receipt link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superman: Option<Superman>,
    /// Optional FFI record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ffi: Option<Ffi>,
    /// Optional sha256 of the previous receipt.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^[0-9a-f]{64}$"))]
    pub previous: Option<String>,
}

impl<'de> Deserialize<'de> for UnitReceipt {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawReceipt {
            schema: String,
            unit: Unit,
            original: Original,
            authorisation: Authorisation,
            evidence: Vec<Evidence>,
            spec: Spec,
            translation: Translation,
            gates: Vec<Gate>,
            verification: Verification,
            rust: RustUnit,
            limitations: Vec<String>,
            verdict: Verdict,
            #[serde(rename = "createdAt")]
            created_at: String,
            #[serde(default, deserialize_with = "present_option")]
            superman: Option<Superman>,
            #[serde(default, deserialize_with = "present_option")]
            ffi: Option<Ffi>,
            #[serde(default, deserialize_with = "present_option")]
            previous: Option<String>,
        }
        let raw = RawReceipt::deserialize(deserializer)?;
        let receipt = Self {
            schema: raw.schema,
            unit: raw.unit,
            original: raw.original,
            authorisation: raw.authorisation,
            evidence: raw.evidence,
            spec: raw.spec,
            translation: raw.translation,
            gates: raw.gates,
            verification: raw.verification,
            rust: raw.rust,
            limitations: raw.limitations,
            verdict: raw.verdict,
            created_at: raw.created_at,
            superman: raw.superman,
            ffi: raw.ffi,
            previous: raw.previous,
        };
        receipt.validate().map_err(D::Error::custom)?;
        Ok(receipt)
    }
}

impl UnitReceipt {
    /// Validate all constraints of the reviewed `crabify.unit-receipt/1`
    /// schema that are not already enforced by Rust's types.
    ///
    /// # Errors
    /// Returns [`Error::Invalid`] naming the first field that violates the
    /// reviewed schema.
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema != SCHEMA_ID {
            return Err(invalid(format!("schema must be `{SCHEMA_ID}`")));
        }
        check_sha256("spec.sha256", &self.spec.sha256)?;
        check_timestamp("spec.approval.at", &self.spec.approval.at)?;
        if self.spec.approval.by.is_empty() {
            return Err(invalid("spec.approval.by must not be empty"));
        }
        self.unit.validate()?;
        self.original.validate()?;
        self.authorisation.validate()?;
        for (index, evidence) in self.evidence.iter().enumerate() {
            check_sha256(&format!("evidence[{index}].digest"), &evidence.digest)?;
        }
        if self.translation.stages.is_empty() {
            return Err(invalid(
                "translation.stages must contain at least one stage",
            ));
        }
        for (index, stage) in self.translation.stages.iter().enumerate() {
            check_sha256(
                &format!("translation.stages[{index}].output_sha256"),
                &stage.output_sha256,
            )?;
        }
        if self.gates.is_empty() {
            return Err(invalid("gates must contain at least one gate"));
        }
        for (index, gate) in self.gates.iter().enumerate() {
            if !is_gate_id(&gate.gate) {
                return Err(invalid(format!(
                    "gates[{index}].gate must match ^V\\d+ [a-z-]+$"
                )));
            }
            if gate.status == GateStatus::Unarmed && gate.reason.is_none() {
                return Err(invalid(format!(
                    "gates[{index}] is unarmed but has no reason"
                )));
            }
        }
        self.verification.validate()?;
        check_sha256("rust.digest", &self.rust.digest)?;
        check_timestamp("createdAt", &self.created_at)?;
        if let Some(superman) = &self.superman {
            check_sha256("superman.receipt_sha256", &superman.receipt_sha256)?;
        }
        if let Some(previous) = &self.previous {
            check_sha256("previous", previous)?;
        }
        Ok(())
    }
}

impl Unit {
    fn validate(&self) -> Result<(), Error> {
        if !is_valid_unit_id(&self.id) {
            return Err(invalid("unit.id must match ^[a-z0-9][a-z0-9-]{0,63}$"));
        }
        if self.requirements.is_empty() {
            return Err(invalid("unit.requirements must not be empty"));
        }
        for requirement in &self.requirements {
            if !is_requirement_id(requirement) {
                return Err(invalid("unit.requirements items must match ^REQ-\\d{3,}$"));
            }
        }
        Ok(())
    }
}

impl Original {
    fn validate(&self) -> Result<(), Error> {
        check_sha256("original.sha256", &self.sha256)
    }
}

impl Authorisation {
    fn validate(&self) -> Result<(), Error> {
        if self.statement.is_empty() {
            return Err(invalid("authorisation.statement must not be empty"));
        }
        if self.recorded_by.is_empty() {
            return Err(invalid("authorisation.recorded_by must not be empty"));
        }
        Ok(())
    }
}

impl Verification {
    fn validate(&self) -> Result<(), Error> {
        if let Some(fuzz) = &self.fuzz {
            if !fuzz.duration_s.is_finite() || fuzz.duration_s < 0.0 {
                return Err(invalid("verification.fuzz.duration_s must be non-negative"));
            }
            if let Some(digest) = &fuzz.corpus_digest {
                check_sha256("verification.fuzz.corpus_digest", digest)?;
            }
        }
        Ok(())
    }
}

/// Outcome of applying the spec §8 verdict policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerdictOutcome {
    /// Computed verdict.
    pub verdict: Verdict,
    /// Process exit code: 1 for any failed gate, 4 for a required unarmed
    /// gate, otherwise 0.
    pub exit_code: i32,
}

/// Whether a gate is optional for a passing verdict.
#[must_use]
pub fn is_optional_gate(gate: &str) -> bool {
    matches!(gate.split_whitespace().next(), Some("V10" | "V11"))
}

/// Apply the spec §8 verdict policy to a set of gate results.
#[must_use]
pub fn evaluate_verdict(gates: &[Gate]) -> VerdictOutcome {
    if gates.iter().any(|gate| gate.status == GateStatus::Fail) {
        return VerdictOutcome {
            verdict: Verdict::Fail,
            exit_code: 1,
        };
    }
    if gates
        .iter()
        .any(|gate| gate.status == GateStatus::Unarmed && !is_optional_gate(&gate.gate))
    {
        return VerdictOutcome {
            verdict: Verdict::Fail,
            exit_code: 4,
        };
    }
    VerdictOutcome {
        verdict: Verdict::Pass,
        exit_code: 0,
    }
}

/// Generate the `schemas/unit-receipt.v1.json` document from [`UnitReceipt`].
///
/// The top-level property set and required list are the contract checked by
/// CRB-006; the `allOf` clause encodes the unarmed-gate reason requirement.
#[must_use]
pub fn generate_schema() -> serde_json::Value {
    let mut schema =
        serde_json::to_value(schemars::schema_for!(UnitReceipt)).unwrap_or(serde_json::Value::Null);
    if let serde_json::Value::Object(map) = &mut schema {
        map.insert(
            "$schema".to_owned(),
            serde_json::Value::String("https://json-schema.org/draft/2020-12/schema".to_owned()),
        );
        map.insert(
            "$id".to_owned(),
            serde_json::Value::String(format!(
                "{}/schemas/unit-receipt.v1.json",
                env!("CARGO_PKG_REPOSITORY")
            )),
        );
        map.insert(
            "title".to_owned(),
            serde_json::Value::String(SCHEMA_ID.to_owned()),
        );
        map.insert(
            "description".to_owned(),
            serde_json::Value::String(
                "One receipt per converted unit. Generated from the Rust types; must match \
                 docs/spec/unit-receipt.v1.schema.json."
                    .to_owned(),
            ),
        );
    }
    normalize_nullable(&mut schema);
    if let Some(defs) = schema
        .get_mut("$defs")
        .and_then(serde_json::Value::as_object_mut)
    {
        if let Some(items) = defs
            .get_mut("Unit")
            .and_then(|unit| unit.get_mut("properties"))
            .and_then(|properties| properties.get_mut("requirements"))
            .and_then(|requirements| requirements.get_mut("items"))
            .and_then(serde_json::Value::as_object_mut)
        {
            items.insert(
                "pattern".to_owned(),
                serde_json::Value::String("^REQ-\\d{3,}$".to_owned()),
            );
        }
        if let Some(duration) = defs
            .get_mut("Fuzz")
            .and_then(|fuzz| fuzz.get_mut("properties"))
            .and_then(|properties| properties.get_mut("duration_s"))
            .and_then(serde_json::Value::as_object_mut)
        {
            duration.insert("minimum".to_owned(), serde_json::json!(0));
        }
        if let Some(gate) = defs.get_mut("Gate") {
            gate["allOf"] = serde_json::json!([{
                "if": { "properties": { "status": { "const": "unarmed" } } },
                "then": { "required": ["reason"] }
            }]);
        }
    }
    schema
}

fn normalize_nullable(value: &mut serde_json::Value) {
    if let serde_json::Value::Object(map) = value {
        let replace_any_of = match map.get("anyOf") {
            Some(serde_json::Value::Array(items)) if items.len() == 2 => {
                let null_branches = items
                    .iter()
                    .filter(|item| {
                        item.get("type").and_then(serde_json::Value::as_str) == Some("null")
                    })
                    .count();
                if null_branches == 1 {
                    items
                        .iter()
                        .find(|item| {
                            item.get("type").and_then(serde_json::Value::as_str) != Some("null")
                        })
                        .and_then(serde_json::Value::as_object)
                        .cloned()
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(branch) = replace_any_of {
            map.remove("anyOf");
            for (key, child) in branch {
                map.entry(key).or_insert(child);
            }
        }
        if let Some(serde_json::Value::Array(types)) = map.get("type").cloned() {
            let filtered: Vec<serde_json::Value> = types
                .into_iter()
                .filter(|entry| entry.as_str() != Some("null"))
                .collect();
            if filtered.len() == 1 {
                if let Some(single) = filtered.into_iter().next() {
                    map.insert("type".to_owned(), single);
                }
            } else if !filtered.is_empty() {
                map.insert("type".to_owned(), serde_json::Value::Array(filtered));
            }
        }
        for child in map.values_mut() {
            normalize_nullable(child);
        }
    } else if let serde_json::Value::Array(items) = value {
        for item in items {
            normalize_nullable(item);
        }
    }
}
