//! Tests for unit receipt types, canonical JSON, schema generation, `receipt
//! verify` and the verdict policy.

use std::fs;

use crabify::receipt::{
    Error, Gate, GateStatus, UnitReceipt, evaluate_verdict, is_valid_unit_id, sha256_hex,
    to_canonical_json, verify_receipt,
};

const RECEIPT: &str = include_str!("fixtures/receipt.json");
const RECEIPT_SHA: &str = include_str!("fixtures/receipt.json.sha256");

fn gate(id: &str, status: GateStatus, reason: Option<&str>) -> Gate {
    Gate {
        gate: id.to_owned(),
        status,
        reason: reason.map(str::to_owned),
        duration_ms: None,
        details: None,
    }
}

#[test]
fn golden_receipt_round_trips_canonically_and_matches_sha256() {
    let receipt: UnitReceipt = serde_json::from_str(RECEIPT).unwrap();
    let canonical = to_canonical_json(&receipt).unwrap();
    assert_eq!(canonical, RECEIPT);
    assert_eq!(sha256_hex(canonical.as_bytes()), RECEIPT_SHA.trim());
    assert!(verify_receipt(RECEIPT.as_bytes(), RECEIPT_SHA).is_ok());
}

#[test]
fn verify_detects_one_byte_receipt_or_digest_change() {
    let changed = RECEIPT.replacen("parse toy", "parse toz", 1);
    assert_ne!(changed, RECEIPT);
    assert!(matches!(
        verify_receipt(changed.as_bytes(), RECEIPT_SHA),
        Err(Error::DigestMismatch)
    ));

    let mut digest = RECEIPT_SHA.trim().to_owned();
    let replacement = if digest.ends_with('0') { '1' } else { '0' };
    digest.replace_range(digest.len() - 1.., &replacement.to_string());
    assert!(matches!(
        verify_receipt(RECEIPT.as_bytes(), &format!("{digest}\n")),
        Err(Error::DigestMismatch)
    ));
}

#[test]
fn unarmed_gate_without_reason_is_rejected_by_types() {
    assert!(serde_json::from_str::<Gate>(r#"{"gate":"V10 miri","status":"unarmed"}"#).is_err());
    assert!(
        serde_json::from_str::<Gate>(
            r#"{"gate":"V10 miri","status":"unarmed","reason":"miri not installed"}"#
        )
        .is_ok()
    );
    assert!(
        serde_json::from_str::<Gate>(r#"{"gate":"V10 miri","status":"unarmed","reason":""}"#)
            .is_ok()
    );
}

#[test]
fn verdict_policy_fail_required_unarmed_and_optional_unarmed() {
    let failed = evaluate_verdict(&[gate("V1 spec-approved", GateStatus::Fail, Some("bad"))]);
    assert_eq!(failed.exit_code, 1);
    assert_eq!(failed.verdict, crabify::receipt::Verdict::Fail);

    let required_unarmed = evaluate_verdict(&[gate(
        "V4 differential-replay",
        GateStatus::Unarmed,
        Some("rea missing"),
    )]);
    assert_eq!(required_unarmed.exit_code, 4);
    assert_eq!(required_unarmed.verdict, crabify::receipt::Verdict::Fail);

    let optional_unarmed = evaluate_verdict(&[
        gate("V10 miri", GateStatus::Unarmed, Some("miri not installed")),
        gate("V11 kani", GateStatus::Unarmed, Some("kani not installed")),
    ]);
    assert_eq!(optional_unarmed.exit_code, 0);
    assert_eq!(optional_unarmed.verdict, crabify::receipt::Verdict::Pass);

    let failed_and_unarmed = evaluate_verdict(&[
        gate("V1 spec-approved", GateStatus::Fail, Some("bad")),
        gate(
            "V4 differential-replay",
            GateStatus::Unarmed,
            Some("rea missing"),
        ),
    ]);
    assert_eq!(failed_and_unarmed.exit_code, 1);
    assert_eq!(failed_and_unarmed.verdict, crabify::receipt::Verdict::Fail);
}

#[test]
fn generated_schema_matches_reviewed_top_level_and_committed_file() {
    let reviewed: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/spec/unit-receipt.v1.schema.json"
    ))
    .unwrap();
    let generated = crabify::receipt::generate_schema();
    let committed: serde_json::Value =
        serde_json::from_str(include_str!("../../../schemas/unit-receipt.v1.json")).unwrap();
    assert_eq!(generated, committed);
    let keys = |value: &serde_json::Value| {
        let mut keys: Vec<_> = value["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        keys.sort();
        keys
    };
    let required = |value: &serde_json::Value| {
        let mut required: Vec<_> = value["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item.as_str().unwrap().to_owned())
            .collect();
        required.sort();
        required
    };
    assert_eq!(keys(&generated), keys(&reviewed));
    assert_eq!(required(&generated), required(&reviewed));
    assert_eq!(generated["title"], "crabify.unit-receipt/1");
    assert_eq!(generated["additionalProperties"], false);
    assert_eq!(
        generated["$defs"]["Gate"]["allOf"][0]["if"]["properties"]["status"]["const"],
        "unarmed"
    );
    assert_eq!(
        generated["$defs"]["Gate"]["allOf"][0]["then"]["required"][0],
        "reason"
    );
    assert_eq!(generated["properties"]["gates"]["minItems"], 1);
    assert_eq!(
        generated["$defs"]["Unit"]["properties"]["requirements"]["items"]["pattern"],
        "^REQ-\\d{3,}$"
    );
    assert_eq!(
        generated["$defs"]["Fuzz"]["properties"]["duration_s"]["minimum"],
        0
    );
    assert_eq!(generated["properties"]["previous"]["type"], "string");
    assert_eq!(
        generated["$defs"]["Stage"]["properties"]["model"]["type"],
        "string"
    );
    assert_eq!(
        generated["$defs"]["Verification"]["properties"]["proptest"]["$ref"],
        "#/$defs/Proptest"
    );
}

#[test]
fn types_reject_invalid_schema_values() {
    let mut receipt: UnitReceipt = serde_json::from_str(RECEIPT).unwrap();
    assert!(receipt.validate().is_ok());
    receipt.created_at = "2026-12-30 00:00:00".to_owned();
    assert!(receipt.validate().is_err());

    let invalid_json = RECEIPT.replacen("\"u-parse\"", "\"U Parse\"", 1);
    assert!(serde_json::from_str::<UnitReceipt>(&invalid_json).is_err());

    let mut null_field: serde_json::Value = serde_json::from_str(RECEIPT).unwrap();
    null_field["previous"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<UnitReceipt>(null_field).is_err());
    let mut null_gate_reason: serde_json::Value = serde_json::from_str(RECEIPT).unwrap();
    null_gate_reason["gates"][0]["reason"] = serde_json::Value::Null;
    assert!(serde_json::from_value::<UnitReceipt>(null_gate_reason).is_err());

    assert!(!is_valid_unit_id("../escape"));
    assert!(!is_valid_unit_id(""));
    assert!(is_valid_unit_id("u-parse-1"));
}

#[test]
fn cli_receipt_verify_accepts_golden_and_rejects_tampering() {
    let dir = tempfile::tempdir().unwrap();
    let receipts = dir.path().join(".crabify").join("receipts");
    fs::create_dir_all(&receipts).unwrap();
    fs::write(receipts.join("u-parse.json"), RECEIPT).unwrap();
    fs::write(receipts.join("u-parse.json.sha256"), RECEIPT_SHA).unwrap();
    let root = dir.path().to_str().unwrap();
    let ok = crabify::run(["-C", root, "receipt", "verify", "u-parse"]);
    assert_eq!(ok.code, 0, "stderr: {}", ok.stderr);
    assert!(ok.stdout.starts_with("receipt u-parse: ok"));

    fs::write(
        receipts.join("u-parse.json"),
        RECEIPT.replacen("parse toy", "parse toz", 1),
    )
    .unwrap();
    let bad = crabify::run(["-C", root, "receipt", "verify", "u-parse"]);
    assert_eq!(bad.code, 1);
    let json = crabify::run(["-C", root, "--json", "receipt", "verify", "u-parse"]);
    assert_eq!(json.code, 1);
    assert_eq!(json.stderr, "");
    let error: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
    assert_eq!(error["error"]["code"], "gate");

    fs::write(receipts.join("u-parse.json"), RECEIPT).unwrap();
    let digest = RECEIPT_SHA.trim();
    let replacement = if digest.ends_with('0') { '1' } else { '0' };
    let mut tampered = digest.to_owned();
    tampered.replace_range(tampered.len() - 1.., &replacement.to_string());
    fs::write(
        receipts.join("u-parse.json.sha256"),
        format!("{tampered}\n"),
    )
    .unwrap();
    let bad_digest = crabify::run(["-C", root, "receipt", "verify", "u-parse"]);
    assert_eq!(bad_digest.code, 1);

    let traversal = crabify::run(["-C", root, "receipt", "verify", "../escape"]);
    assert_eq!(traversal.code, 2);

    let missing = crabify::run(["-C", root, "receipt", "verify", "u-missing"]);
    assert_eq!(missing.code, 3);
}

#[test]
fn cli_receipt_verify_json_success_is_one_document() {
    let dir = tempfile::tempdir().unwrap();
    let receipts = dir.path().join(".crabify").join("receipts");
    fs::create_dir_all(&receipts).unwrap();
    fs::write(receipts.join("u-parse.json"), RECEIPT).unwrap();
    fs::write(receipts.join("u-parse.json.sha256"), RECEIPT_SHA).unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run(["-C", root, "--json", "receipt", "verify", "u-parse"]);
    assert_eq!(out.code, 0, "stderr: {}", out.stderr);
    assert_eq!(out.stderr, "");
    let value: serde_json::Value = serde_json::from_str(&out.stdout).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["command"], "receipt verify");
    assert_eq!(value["unit"], "u-parse");
}

#[test]
fn unit_mismatch_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let receipts = dir.path().join(".crabify").join("receipts");
    fs::create_dir_all(&receipts).unwrap();
    fs::write(receipts.join("u-other.json"), RECEIPT).unwrap();
    fs::write(receipts.join("u-other.json.sha256"), RECEIPT_SHA).unwrap();
    let root = dir.path().to_str().unwrap();
    let out = crabify::run(["-C", root, "receipt", "verify", "u-other"]);
    assert_eq!(out.code, 1);
}
