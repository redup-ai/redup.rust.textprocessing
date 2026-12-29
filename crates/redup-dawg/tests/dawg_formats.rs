//! Integration tests over synthetic DAWG 0.8 files.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

mod support;

use redup_dawg::{
    BytesDawg, CharReplaces, CompletionDawg, Dawg, DawgError, IntCompletionDawg, IntDawg,
    PAYLOAD_SEPARATOR, RecordDawg,
};
use support::{DawgBuilder, base64_encode};

#[test]
fn int_dawg_reads_keys_and_values() {
    let mut builder = DawgBuilder::new();
    builder
        .insert(b"cat", 7)
        .insert(b"cats", 42)
        .insert(b"car", 9)
        .insert("яблоко".as_bytes(), 3);
    let bytes = builder.to_units_bytes();
    let dawg = IntDawg::from_bytes(&bytes).unwrap();

    assert_eq!(dawg.get("cat"), Some(7));
    assert_eq!(dawg.get("cats"), Some(42));
    assert_eq!(dawg.get("car"), Some(9));
    assert_eq!(dawg.get("яблоко"), Some(3));
    assert_eq!(dawg.get("c"), None);
    assert_eq!(dawg.get("ca"), None);
    assert_eq!(dawg.get("cattle"), None);
    assert_eq!(dawg.get(""), None);
    assert!(dawg.contains("cats"));
    assert!(!dawg.contains("catz"));
    assert!(dawg.unit_count() > 0);
}

#[test]
fn plain_dawg_exposes_prefixes() {
    let mut builder = DawgBuilder::new();
    builder
        .insert(b"a", 1)
        .insert(b"ab", 2)
        .insert(b"abc", 3)
        .insert(b"abd", 4);
    let bytes = builder.to_units_bytes();
    let dawg = Dawg::from_bytes(&bytes).unwrap();

    assert!(dawg.contains("abc"));
    assert_eq!(dawg.find("abd"), Some(4));
    assert_eq!(dawg.find("abe"), None);
    assert_eq!(dawg.prefixes("abc"), vec!["a", "ab", "abc"]);
    assert_eq!(dawg.prefixes("abx"), vec!["a", "ab"]);
    assert!(dawg.prefixes("zzz").is_empty());
}

#[test]
fn completion_dawg_enumerates_keys() {
    let mut builder = DawgBuilder::new();
    builder
        .insert_key(b"car")
        .insert_key(b"cat")
        .insert_key(b"cats")
        .insert_key(b"dog");
    let bytes = builder.to_completion_bytes();
    let dawg = CompletionDawg::from_bytes(&bytes).unwrap();

    assert!(dawg.contains("cats"));
    assert!(!dawg.contains("ca"));
    assert_eq!(dawg.keys("ca"), vec!["car", "cat", "cats"]);
    assert_eq!(dawg.keys("do"), vec!["dog"]);
    assert_eq!(dawg.keys(""), vec!["car", "cat", "cats", "dog"]);
    assert!(dawg.keys("x").is_empty());
}

#[test]
fn int_completion_dawg_returns_items() {
    let mut builder = DawgBuilder::new();
    builder
        .insert(b"alpha", 1)
        .insert(b"alps", 2)
        .insert(b"beta", 3);
    let bytes = builder.to_completion_bytes();
    let dawg = IntCompletionDawg::from_bytes(&bytes).unwrap();

    assert_eq!(dawg.get("alpha"), Some(1));
    assert_eq!(dawg.get("al"), None);
    assert!(dawg.contains("beta"));
    assert_eq!(dawg.keys("al"), vec!["alpha", "alps"]);
    assert_eq!(
        dawg.items("al"),
        vec![("alpha".to_string(), 1), ("alps".to_string(), 2)]
    );
    let all = dawg.items("");
    assert_eq!(
        all,
        vec![
            ("alpha".to_string(), 1),
            ("alps".to_string(), 2),
            ("beta".to_string(), 3),
        ]
    );
    assert!(dawg.items("zzz").is_empty());
}

#[test]
fn bytes_dawg_reads_payloads_and_similar_items() {
    let mut builder = DawgBuilder::new();
    let mut insert = |key: &str, payloads: &[&[u8]]| {
        for payload in payloads {
            let mut full = Vec::new();
            full.extend_from_slice(key.as_bytes());
            full.push(PAYLOAD_SEPARATOR);
            full.extend_from_slice(base64_encode(payload).as_bytes());
            builder.insert_key(&full);
        }
    };
    insert("cat", &[b"one", b"two"]);
    insert("cot", &[b"B"]);
    insert("cut", &[b"C"]);
    let bytes = builder.to_completion_bytes();
    let dawg = BytesDawg::from_bytes(&bytes).unwrap();

    assert!(dawg.contains("cat"));
    assert!(!dawg.contains("ca"));
    assert!(!dawg.contains("dog"));

    let mut cat_payloads = dawg.get("cat").unwrap();
    cat_payloads.sort();
    assert_eq!(cat_payloads, vec![b"one".to_vec(), b"two".to_vec()]);
    assert_eq!(dawg.get("cot"), Some(vec![b"B".to_vec()]));
    assert_eq!(dawg.get("dog"), None);

    let keys = dawg.keys("ca");
    assert_eq!(keys, vec!["cat", "cat"]);

    // No replacement: exact key only.
    let exact = dawg.similar_items("cat", &CharReplaces::empty());
    assert_eq!(exact.len(), 1);
    assert_eq!(exact[0].0, "cat");

    let replaced = dawg.similar_items("cit", &CharReplaces::new([('i', 'a')]));
    assert_eq!(replaced.len(), 1);
    assert_eq!(replaced[0].0, "cat");
    let mut values = replaced[0].1.clone();
    values.sort();
    assert_eq!(values, vec![b"one".to_vec(), b"two".to_vec()]);

    // Duplicate source characters: the last replacement wins.
    let values = dawg.similar_item_values("cit", &CharReplaces::new([('i', 'a'), ('i', 'o')]));
    assert_eq!(values, vec![vec![b"B".to_vec()]]);

    let raw = dawg.completion_keys("ca");
    assert_eq!(raw.len(), 2);
    assert!(raw.iter().all(|key| key.starts_with("cat\u{1}")));
}

#[test]
fn record_dawg_decodes_big_endian_records() {
    let mut builder = DawgBuilder::new();
    let mut insert = |key: &str, bytes: &[u8]| {
        let mut full = Vec::new();
        full.extend_from_slice(key.as_bytes());
        full.push(PAYLOAD_SEPARATOR);
        full.extend_from_slice(base64_encode(bytes).as_bytes());
        builder.insert_key(&full);
    };
    insert("car", &[0, 2, 0, 5]);
    insert("cat", &[0, 7, 0, 1]);
    let bytes = builder.to_completion_bytes();

    let dawg = RecordDawg::from_bytes(&bytes, 2).unwrap();
    assert_eq!(dawg.get("car").unwrap(), Some(vec![vec![2, 5]]));
    assert_eq!(dawg.get("cat").unwrap(), Some(vec![vec![7, 1]]));
    assert_eq!(dawg.get("cut").unwrap(), None);
    assert_eq!(dawg.keys("ca"), vec!["car", "cat"]);

    let similar = dawg
        .similar_items("cit", &CharReplaces::new([('i', 'a')]))
        .unwrap();
    assert_eq!(similar.len(), 1);
    assert_eq!(similar[0].0, "cat");
    assert_eq!(similar[0].1, vec![vec![7, 1]]);

    let mismatched = RecordDawg::from_bytes(&bytes, 3).unwrap();
    let err = mismatched.get("car").unwrap_err();
    assert!(err.message().contains("record size mismatch"), "{err}");
}

#[test]
fn rejects_truncated_or_invalid_files() {
    assert!(matches!(IntDawg::from_bytes(b"abc"), Err(DawgError { .. })));
    let bad_body = [2u32.to_le_bytes(), [0u8; 4]].concat();
    let err = IntDawg::from_bytes(&bad_body).unwrap_err();
    assert!(err.message().contains("truncated dawg body"), "{err}");

    let mut completion = DawgBuilder::new();
    completion.insert_key(b"a");
    let mut bytes = completion.to_completion_bytes();
    bytes.truncate(bytes.len() - 1);
    let err = CompletionDawg::from_bytes(&bytes).unwrap_err();
    assert!(err.message().contains("truncated guide body"), "{err}");

    assert!(RecordDawg::from_bytes(&bytes, 0).is_err());
}
