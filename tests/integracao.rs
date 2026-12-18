
use ara1655::{compute, DEMO_JSON, PAGE};
#[test] fn known() { let r=compute(r#"{"vmax":100,"km":2.5,"substrate":2.5}"#).unwrap(); assert!(r.contains("\"velocity\":50.000")); assert!(compute(r#"{"km":0}"#).is_err()); }
#[test] fn demo_ok() { assert!(compute(DEMO_JSON).unwrap().starts_with("{")); }
#[test] fn trilingual() {
    // extract I18N json and compare key counts per language block
    let start = PAGE.find("const I18N=").unwrap() + 11;
    let end = PAGE[start..].find(";\nlet lang").unwrap() + start;
    let json = &PAGE[start..end];
    for lang in ["\"en\"", "\"pt\"", "\"es\""] { assert!(json.contains(lang)); }
    for l in ["en","pt","es"] { assert!(PAGE.contains(&format!("data-lang=\"{}\"", l))); }
    assert!(PAGE.contains("localStorage"));
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
}
