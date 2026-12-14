use super::*;

#[test]
fn transport_errors_and_forced_fallback_decode_in_both_consumers() {
    struct Failing;
    impl Serialize for Failing {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom("deliberate test failure"))
        }
    }
    let expected = WasmErrorResponse {
        status: "error".into(),
        action: None,
        error: "internal transport error serialization failed".into(),
    };
    assert_eq!(
        serialize_transport(&expected, true).unwrap(),
        TRANSPORT_ERROR_JSON
    );
    assert_eq!(
        serialize_transport(&expected, false).unwrap(),
        TRANSPORT_ERROR_BINARY
    );
    let frames: Vec<_> = [true, false]
        .into_iter()
        .flat_map(|json| {
            [
                transport("missing", "{}", json),
                serialize_transport_error(&Failing, json),
            ]
            .map(|bytes| (json, bytes))
        })
        .collect();
    for (json, bytes) in &frames {
        if *json {
            let value: Value = serde_json::from_slice(bytes).unwrap();
            assert_eq!(value["status"], "error");
            assert!(value["error"].as_str().is_some_and(|s| !s.is_empty()));
        }
    }
    use std::io::Write;
    use std::process::{Command, Stdio};
    let decoder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("js/wire.js");
    let mut child = Command::new("node").args(["-e", r#"
const assert = require('node:assert/strict');
const { decodeWire } = require(process.argv[1]);
const frames = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
for (const [json, bytes] of frames) {
  const value = json ? JSON.parse(Buffer.from(bytes).toString()) : decodeWire(Uint8Array.from(bytes));
  assert.equal(value.status, 'error');
  assert.equal(typeof value.error, 'string');
  assert(value.error.length > 0);
}
assert.deepEqual(JSON.parse(Buffer.from(frames[1][1]).toString()), decodeWire(Uint8Array.from(frames[3][1])));
assert.deepEqual(JSON.parse(Buffer.from(frames[0][1]).toString()), decodeWire(Uint8Array.from(frames[2][1])));
assert.equal(decodeWire(Uint8Array.from(frames[2][1])).action, 'missing');
"#]).arg(decoder).stdin(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&frames).unwrap())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn wire_golden_bytes_preserve_dictionary_and_exact_integer_spelling() {
    // Independently written v1 frame: ["x", "x", 2^53].
    let encoded = crate::wire::encode(&("x", "x", 9_007_199_254_740_992u64)).unwrap();
    let mut expected = b"NTE\x01\x06\x04\x01\0\0\0x\x05\0\0\0\0\x09\x04\x10\0\0\0".to_vec();
    expected.extend_from_slice(b"9007199254740992");
    expected.push(8);
    assert_eq!(encoded, expected);
    assert_eq!(crate::wire::encode(&f64::NAN).unwrap(), b"NTE\x01\0");

    // Field names share dictionary indices with ordinary strings in either order.
    #[derive(Serialize)]
    struct Row {
        name: &'static str,
        slot: &'static str,
    }
    let rows = [
        Row {
            name: "slot",
            slot: "one",
        },
        Row {
            name: "name",
            slot: "two",
        },
    ];
    let fields = ("name", rows, "slot");
    let maps = serde_json::to_value(&fields).unwrap();
    assert_eq!(
        crate::wire::encode(&fields).unwrap(),
        crate::wire::encode(&maps).unwrap()
    );
}

#[test]
fn wire_preserves_raw_receipts_and_full_width_numeric_tokens() {
    for text in [i128::MIN.to_string(), u128::MAX.to_string()] {
        let value: Value = serde_json::from_str(&text).unwrap();
        let mut expected = b"NTE\x01\x09\x04".to_vec();
        expected.extend_from_slice(&(text.len() as u32).to_le_bytes());
        expected.extend_from_slice(text.as_bytes());
        assert_eq!(crate::wire::encode(&value).unwrap(), expected);
    }
    let text = r#"{"receipt":340282366920938463463374607431768211455}"#;
    let raw = serde_json::value::RawValue::from_string(text.into()).unwrap();
    let mut expected = b"NTE\x01\x0a\x04".to_vec();
    expected.extend_from_slice(&(text.len() as u32).to_le_bytes());
    expected.extend_from_slice(text.as_bytes());
    assert_eq!(crate::wire::encode(&raw).unwrap(), expected);
}

#[test]
fn wire_interns_canonical_rational_strings_without_precision_loss() {
    use ntesim_core::{combat::exact::ExactFraction, formula::Ratio, kernel::state::WideFraction};

    let exact = ExactFraction::new(u128::MAX, u128::MAX - 1).unwrap();
    let ratio = Ratio {
        numerator: 18,
        denominator: 100,
    };
    let wide = WideFraction {
        numerator: "340282366920938463463374607431768211457".into(),
        denominator: "9007199254740993".into(),
    };
    let payload = serde_json::json!([exact, exact, ratio, wide, wide]);
    let encoded = crate::wire::encode(&payload).unwrap();
    // Repeated ExactFraction and WideFraction instances collapse to 5-byte references.
    let expected_exact = format!("{}/{}", u128::MAX, u128::MAX - 1);
    let expected_wide = "340282366920938463463374607431768211457/9007199254740993";
    assert_eq!(encoded[4], 6); // ARRAY
    assert_eq!(encoded[5], 4); // STRING (exact #1)
    assert!(encoded.len() < expected_exact.len() * 2 + expected_wide.len() * 2 + 30);

    use std::io::Write;
    use std::process::{Command, Stdio};
    let decoder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("js/wire.js");
    let mut child = Command::new("node")
        .args([
            "-e",
            r#"
const assert = require('node:assert/strict');
const { decodeWire } = require(process.argv[1]);
const { encoded, expected } = JSON.parse(require('node:fs').readFileSync(0, 'utf8'));
assert.deepEqual(decodeWire(Uint8Array.from(encoded)), expected);
"#,
        ])
        .arg(decoder)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            &serde_json::to_vec(&serde_json::json!({
                "encoded": encoded,
                "expected": [expected_exact, expected_exact, "18/100", expected_wide, expected_wide],
            }))
            .unwrap(),
        )
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
