use crate::CclPlugin;
use nu_plugin::{EngineInterface, EvaluatedCall, SimplePluginCommand};
use nu_protocol::{
    Category, Example, LabeledError, Signature, Type, Value,
};
use std::fmt::Write;

pub struct ToCcl;

impl SimplePluginCommand for ToCcl {
    type Plugin = CclPlugin;

    fn name(&self) -> &str {
        "to ccl"
    }

    fn description(&self) -> &str {
        "Convert value to CCL (Configuration Command Language) text."
    }

    fn signature(&self) -> Signature {
        Signature::build(self.name())
            .input_output_type(Type::Any, Type::String)
            .category(Category::Formats)
    }

    fn examples(&self) -> Vec<Example<'_>> {
        vec![
            Example {
                example: "{ a: 1 } | to ccl",
                description: "Convert record to CCL",
                result: Some(Value::test_string("a = 1\n")),
            }
        ]
    }

    fn run(
        &self,
        _plugin: &CclPlugin,
        _engine: &EngineInterface,
        _call: &EvaluatedCall,
        input: &Value,
    ) -> Result<Value, LabeledError> {
        let span = input.span();
        let ccl_string = to_ccl_string(input).map_err(|e| LabeledError::new(e)
            .with_label("Error converting to CCL", span)
        )?;

        Ok(Value::string(ccl_string, span))
    }
}

fn to_ccl_string(v: &Value) -> Result<String, String> {
    let mut out = String::new();
    format_ccl_value(v, &mut out, 0)?;
    Ok(out)
}

fn format_ccl_value(v: &Value, out: &mut String, indent: usize) -> Result<(), String> {
    match v {
        Value::Record { val, .. } => {
            for (key, value) in val.iter() {
                 write!(out, "{}{} =", "  ".repeat(indent), key).map_err(|e| e.to_string())?;
                 
                 match value {
                    Value::Record { .. } => {
                         writeln!(out).map_err(|e| e.to_string())?;
                         format_ccl_value(value, out, indent + 1)?;
                    }
                    Value::List { .. } => {
                         writeln!(out).map_err(|e| e.to_string())?;
                         format_ccl_value(value, out, indent)?; // List items use same base indent + bullet offset
                    }
                    _ => {
                        write!(out, " ").map_err(|e| e.to_string())?;
                        format_ccl_value(value, out, indent)?;
                        writeln!(out).map_err(|e| e.to_string())?;
                    }
                 }
            }
        }
        Value::List { vals, .. } => {
            for val in vals {
                write!(out, "{}   = ", "  ".repeat(indent)).map_err(|e| e.to_string())?;
                match val {
                     Value::Record { .. } | Value::List { .. } => {
                         writeln!(out).map_err(|e| e.to_string())?;
                         format_ccl_value(val, out, indent + 1)?; 
                     }
                     _ => {
                         format_ccl_value(val, out, indent)?;
                         writeln!(out).map_err(|e| e.to_string())?;
                     }
                }
            }
        }
        Value::String { val, .. } => {
            if val.contains(' ') || val.chars().any(|c| !c.is_alphanumeric() && c != '_' && c != '-' && c != '.') || val.is_empty() {
                write!(out, "\"{}\"", val).map_err(|e| e.to_string())?;
            } else {
                 write!(out, "{}", val).map_err(|e| e.to_string())?;
            }
        }
        Value::Int { val, .. } => {
            write!(out, "{}", val).map_err(|e| e.to_string())?;
        }
        Value::Float { val, .. } => {
            write!(out, "{}", val).map_err(|e| e.to_string())?;
        }
        Value::Bool { val, .. } => {
            write!(out, "{}", val).map_err(|e| e.to_string())?;
        }
        Value::Nothing { .. } => {
             write!(out, "null").map_err(|e| e.to_string())?;
        }
        _ => return Err(format!("Unsupported type for CCL: {}", v.get_type())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_to_ccl_record() {
        let record = Value::test_record(nu_protocol::record! {
            "a" => Value::test_int(1),
            "b" => Value::test_string("foo"),
            "c" => Value::test_string("string with spaces"),
        });
        
        let ccl = to_ccl_string(&record).unwrap();
        // Expect "a = 1\nb = foo\nc = \"string with spaces\"\n"
        assert!(ccl.contains("a = 1"));
        assert!(ccl.contains("b = foo"));
        assert!(ccl.contains("c = \"string with spaces\""));
    }

    #[test]
    fn test_to_ccl_vertical_list() {
        let record = Value::test_record(nu_protocol::record! {
            "features" => Value::test_list(vec![
                Value::test_string("speed"),
                Value::test_string("logic"),
            ]),
        });

        let ccl = to_ccl_string(&record).unwrap();
        // features =
        //    = speed
        //    = logic
        assert!(ccl.contains("features =\n"));
        assert!(ccl.contains("   = speed\n"));
        assert!(ccl.contains("   = logic\n"));
    }

    #[test]
    fn test_to_ccl_nested() {
         let inner = Value::test_record(nu_protocol::record! {
             "x" => Value::test_bool(true),
         });
         let outer = Value::test_record(nu_protocol::record! {
             "group" => inner,
         });
         
         let ccl = to_ccl_string(&outer).unwrap();
         // Expect group =\n  x = true\n
         println!("DEBUG: Nested CCL:\n{}", ccl);
         assert!(ccl.contains("group =\n"));
         assert!(ccl.contains("  x = true"));
         assert!(!ccl.contains("{"));
         assert!(!ccl.contains("}"));

         // User example: {a: 4, b: {c: 4}}
         let user_inner = Value::test_record(nu_protocol::record! {
             "c" => Value::test_int(4),
         });
         let user_outer = Value::test_record(nu_protocol::record! {
             "a" => Value::test_int(4),
             "b" => user_inner,
         });
         let user_ccl = to_ccl_string(&user_outer).unwrap();
         println!("DEBUG: User CCL:\n{}", user_ccl);
         assert!(user_ccl.contains("a = 4"));
         assert!(user_ccl.contains("b =\n"));
         assert!(user_ccl.contains("  c = 4"));
    }

    #[test]
    fn test_to_ccl_list_top_level() {
        let list = Value::test_list(vec![
            Value::test_int(1),
            Value::test_int(2),
        ]);
        let ccl = to_ccl_string(&list).unwrap();
        // Expect:
        //    = 1
        //    = 2
        println!("DEBUG: Top List CCL:\n{}", ccl);
        assert!(ccl.contains("   = 1"));
        assert!(ccl.contains("   = 2"));
    }
}
