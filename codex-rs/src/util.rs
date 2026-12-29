use serde_json::{json, Value};

pub fn json_ok(data: Value) -> Value {
    let mut obj = json!({ "ok": true });
    if let (Some(base), Some(extra)) = (obj.as_object_mut(), data.as_object()) {
        for (k, v) in extra {
            base.insert(k.clone(), v.clone());
        }
        return Value::Object(base.clone());
    }
    // If data isn't an object, wrap it.
    if let Some(base) = obj.as_object_mut() {
        base.insert("data".to_string(), data);
    }
    obj
}

pub fn json_err(message: impl Into<String>) -> Value {
    json!({
        "ok": false,
        "error": message.into()
    })
}
