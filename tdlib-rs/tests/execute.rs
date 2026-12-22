// Requires the system-wide tdjson library, which is not linked with the `docs` feature
#![cfg(not(feature = "docs"))]

use serde_json::json;

#[test]
fn runs_without_a_client() {
    let response = tdlib_rs::execute(json!({
        "@type": "setLogVerbosityLevel",
        "new_verbosity_level": 1,
    }))
    .unwrap();
    assert_eq!(response["@type"], "ok");

    let level = tdlib_rs::execute(json!({"@type": "getLogVerbosityLevel"})).unwrap();
    assert_eq!(level["verbosity_level"], 1);
}

#[test]
fn text_with_a_nul_is_escaped() {
    let response = tdlib_rs::execute(json!({
        "@type": "getTextEntities",
        "text": "\0 @telegram",
    }))
    .unwrap();
    assert_eq!(response["@type"], "textEntities");
}

#[test]
fn errors_are_returned() {
    // Neither a method that needs a client nor one that doesn't exist
    for method in ["getMe", "noSuchMethod"] {
        let error = tdlib_rs::execute(json!({"@type": method})).unwrap_err();
        assert!(error.code > 0, "{method}");
        assert!(!error.message.is_empty(), "{method}");
    }
}
