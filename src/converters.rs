use nu_protocol::{Record, ShellError, Span, Value};
use serde_json::Value as JsonValue;

pub fn to_nu_value(v: &JsonValue, span: Span) -> Value {
    match v {
        JsonValue::Null => Value::nothing(span),
        JsonValue::Bool(b) => Value::bool(*b, span),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Value::int(i, span)
            } else if let Some(f) = n.as_f64() {
                Value::float(f, span)
            } else {
                Value::string(n.to_string(), span)
            }
        }
        JsonValue::String(s) => {
            if let Some(list_val) = crate::ccl_list_parser::parse_ccl_string_as_list(s, span) {
                list_val
            } else if s.contains('\n') {
                 // Try parsing as nested CCL record if it has lines
                 // But first, dedent the string to handle indentation
                 let lines: Vec<&str> = s.lines().collect();
                 let mut min_indent = usize::MAX;
                 let mut first_line_indent = 0;
                 // Check if first line has 0 indent and subsequent lines have more
                 if !lines.is_empty() {
                     first_line_indent = lines[0].chars().take_while(|c| c.is_whitespace()).count();
                 }

                 for (i, line) in lines.iter().enumerate() {
                     if line.trim().is_empty() { continue; }
                     // Skip first line for min_indent calc if we suspect strip
                     if i == 0 && first_line_indent == 0 && lines.len() > 1 {
                         continue;
                     }
                     let indent = line.chars().take_while(|c| c.is_whitespace()).count();
                     if indent < min_indent { min_indent = indent; }
                 }
                 
                 let dedented = if min_indent > 0 && min_indent != usize::MAX {
                     lines.iter().enumerate().map(|(i, l)| {
                         if i == 0 && first_line_indent == 0 {
                             l // Keep first line as is (0 indent)
                         } else if l.len() >= min_indent { 
                             &l[min_indent..] 
                         } else { 
                             l 
                         }
                     }).collect::<Vec<_>>().join("\n")
                 } else {
                     s.to_string()
                 };

                 if let Some(map) = serde_ccl::from_str::<serde_json::Map<String, JsonValue>>(&dedented).ok().filter(|m| !m.is_empty()) {
                     return to_nu_value(&JsonValue::Object(map), span);
                 }
                 Value::string(s.clone(), span)
            } else {
                Value::string(s.clone(), span)
            }
        },
        JsonValue::Array(a) => {
            let inner: Vec<Value> = a.iter().map(|x| to_nu_value(x, span)).collect();
            Value::list(inner, span)
        }
        JsonValue::Object(o) => {
            let mut record = Record::new();
            for (k, v) in o {
                record.push(k.clone(), to_nu_value(v, span));
            }
            Value::record(record, span)
        }
    }
}

#[allow(dead_code)]
#[allow(clippy::result_large_err)]
pub fn to_json_value(v: &Value) -> Result<JsonValue, ShellError> {
    match v {
        Value::Nothing { .. } => Ok(JsonValue::Null),
        Value::Bool { val, .. } => Ok(JsonValue::Bool(*val)),
        Value::Int { val, .. } => Ok(JsonValue::Number((*val).into())),
        Value::Float { val, .. } => {
            if let Some(n) = serde_json::Number::from_f64(*val) {
                Ok(JsonValue::Number(n))
            } else {
                // NaN or Infinity not supported in standard JSON
                Ok(JsonValue::Null)
            }
        }
        Value::String { val, .. } => Ok(JsonValue::String(val.clone())),
        Value::List { vals, .. } => {
            let mut vec = Vec::new();
            for item in vals {
                vec.push(to_json_value(item)?);
            }
            Ok(JsonValue::Array(vec))
        }
        Value::Record { val, .. } => {
            let mut map = serde_json::Map::new();
            for (k, v) in val.iter() {
                map.insert(k.clone(), to_json_value(v)?);
            }
            Ok(JsonValue::Object(map))
        }
        _ => Err(ShellError::GenericError {
            error: "Cannot convert to JSON".into(),
            msg: format!("Unsupported type: {}", v.get_type()),
            span: Some(v.span()),
            help: None,
            inner: vec![],
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_to_nu_value() {
        let span = Span::test_data();
        let json_val = json!({
            "a": 1,
            "b": "string",
            "c": [true, 2.5, null],
            "d": { "nested": "object" }
        });

        let nu_val = to_nu_value(&json_val, span);

        match nu_val {
            Value::Record { val, .. } => {
                assert_eq!(val.get("a").unwrap().as_int().unwrap(), 1);
                assert_eq!(val.get("b").unwrap().as_str().unwrap(), "string");
                
                let list = val.get("c").unwrap().as_list().unwrap();
                assert!(list[0].as_bool().unwrap());
                assert_eq!(list[1].as_float().unwrap(), 2.5);
                assert!(matches!(list[2], Value::Nothing { .. }));

                let nested = val.get("d").unwrap().as_record().unwrap();
                assert_eq!(nested.get("nested").unwrap().as_str().unwrap(), "object");
            }
            _ => panic!("Expected Record"),
        }
    }

    #[test]
    fn test_to_json_value() {
        let span = Span::test_data();
        let mut record = Record::new();
        record.push("a", Value::int(1, span));
        record.push("b", Value::string("string", span));
        record.push("c", Value::list(vec![
            Value::bool(true, span),
            Value::float(2.5, span),
            Value::nothing(span),
        ], span));
        
        let nu_val = Value::record(record, span);
        let json_val = to_json_value(&nu_val).unwrap();

        assert_eq!(json_val["a"], 1);
        assert_eq!(json_val["b"], "string");
        assert_eq!(json_val["c"][0], true);
        assert_eq!(json_val["c"][1], 2.5);
        assert_eq!(json_val["c"][2], JsonValue::Null);
    }
}
