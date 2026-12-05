use serde_json::{Value, json};

fn main() -> Result<(), serde_json::Error> {
    let v = json!({
        "name": "ana",
        "tags": ["admin", "beta"],
        "address": { "city": "Damascus", "zip": null }
    }); // build JSON without defining a struct

    println!("name: {}", v["name"]); // indexing returns Value::Null when missing
    println!("first tag: {}", v["tags"][0].as_str().unwrap_or("none"));
    println!("missing: {}", v["nope"]["deeper"]);
    println!("city via pointer: {:?}", v.pointer("/address/city"));

    let mut doc: Value = serde_json::from_str(r#"{"count": 1}"#)?;
    doc["count"] = json!(doc["count"].as_i64().unwrap_or(0) + 1);
    doc["updated"] = Value::Bool(true);
    println!("{doc}");
    println!("{}", serde_json::to_string_pretty(&json!({ "ok": true, "items": [1, 2] }))?);

    if let Value::Object(map) = &v {
        let mut keys: Vec<_> = map.keys().collect();
        keys.sort();
        println!("keys: {keys:?}");
    }
    Ok(())
}
