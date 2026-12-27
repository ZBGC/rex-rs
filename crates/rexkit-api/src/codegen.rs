//! Code generator converting Rex Server API JSON Schemas into typed Rust structs.

use crate::types::MethodDescriptor;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;

const VALUE: &str = "serde_json::Value";

/// Generates Rust request and response structs for one method.
///
/// Get the descriptor from [`RexClient::describe_method`](crate::RexClient::describe_method).
pub fn generate_rust_types(descriptor: &MethodDescriptor) -> String {
    let base = to_pascal_case(&descriptor.name);
    let mut out = format!(
        "// Generated from the Rex API method `{}`.\n",
        descriptor.name
    );
    for (kind, schema) in [
        ("Request", &descriptor.input_schema),
        ("Response", &descriptor.output_schema),
    ] {
        if let Some(schema) = schema {
            let doc = format!("{kind} of `{}`.", descriptor.name);
            emit_struct(&mut out, &format!("{base}{kind}"), &doc, schema);
        }
    }
    out
}

/// Generates the module [`methods`](crate::methods): a typed method, with its request and
/// response, for everything in `methods` that has schemas.
pub fn generate_rust_client(methods: &[MethodDescriptor]) -> String {
    let mut calls = String::new();
    let mut types = String::new();
    for method in methods {
        let (Some(input), Some(output)) = (&method.input_schema, &method.output_schema) else {
            continue;
        };
        let name = &method.name;
        let base = to_pascal_case(name);
        let ident = sanitize_rust_ident(name);
        let request = has_properties(input);
        let response = has_properties(output);
        if request {
            let doc = format!("Request of [`Methods::{ident}`].");
            emit_struct(&mut types, &format!("{base}Request"), &doc, input);
        }
        if response {
            let doc = format!("Response of [`Methods::{ident}`].");
            emit_struct(&mut types, &format!("{base}Response"), &doc, output);
        }

        calls.push('\n');
        emit_doc(&mut calls, "    ", &method.description);
        let (parameter, argument) = if request {
            (format!(", request: &{base}Request"), "request")
        } else {
            (String::new(), "&serde_json::json!({})")
        };
        let result = if response {
            format!("{base}Response")
        } else {
            "()".to_owned()
        };
        let _ = writeln!(
            calls,
            "    pub async fn {ident}(&self{parameter}) -> Result<{result}> {{"
        );
        if response {
            let _ = writeln!(calls, "        self.0.call(\"{name}\", {argument}).await");
        } else {
            let _ = writeln!(
                calls,
                "        self.0.call::<_, {VALUE}>(\"{name}\", {argument}).await.map(drop)"
            );
        }
        calls.push_str("    }\n");
    }
    format!(
        "// Generated from `rex api list --json` by `cargo run -p rexkit-api --example generate`.\n\
         // Don't edit it.\n\n\
         use crate::{{Result, RexClient}};\n\n\
         /// Rex's API methods. Get this from [`RexClient::methods`].\n\
         #[derive(Debug, Clone, Copy)]\n\
         pub struct Methods<'a>(pub(crate) &'a RexClient);\n\n\
         impl Methods<'_> {{{calls}}}\n{types}"
    )
}

fn has_properties(schema: &Value) -> bool {
    schema["properties"]
        .as_object()
        .is_some_and(|properties| !properties.is_empty())
}

fn emit_doc(out: &mut String, indent: &str, text: &str) {
    for line in text.lines() {
        let _ = writeln!(out, "{indent}/// {}", line.trim());
    }
}

/// Writes a struct, and those that its fields need.
fn emit_struct(out: &mut String, name: &str, doc: &str, schema: &Value) {
    let required: BTreeSet<&str> = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let mut nested = String::new();
    out.push('\n');
    emit_doc(out, "", doc);
    // Defaults let a response from a newer or older Rex still be read.
    out.push_str(
        "#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]\n\
         #[serde(default)]\n",
    );
    let _ = writeln!(out, "pub struct {name} {{");
    for (field, schema) in schema["properties"].as_object().into_iter().flatten() {
        let (kind, nullable) = rust_type(
            &mut nested,
            &format!("{name}{}", to_pascal_case(field)),
            schema,
        );
        emit_doc(out, "    ", schema["description"].as_str().unwrap_or(""));
        let ident = sanitize_rust_ident(field);
        if ident.trim_start_matches("r#") != field {
            let _ = writeln!(out, "    #[serde(rename = {field:?})]");
        }
        if !required.contains(field.as_str()) {
            out.push_str("    #[serde(skip_serializing_if = \"Option::is_none\")]\n");
        } else if !nullable {
            let _ = writeln!(out, "    pub {ident}: {kind},");
            continue;
        }
        // A field that is required but can be null has to be sent as null.
        let _ = writeln!(out, "    pub {ident}: Option<{kind}>,");
    }
    out.push_str("}\n");
    out.push_str(&nested);
}

/// Returns the Rust type for a schema, and whether it can be null. Writes the structs it needs to
/// `out`, with names that start with `name`.
fn rust_type(out: &mut String, name: &str, schema: &Value) -> (String, bool) {
    let kinds: Vec<&str> = match &schema["type"] {
        Value::String(kind) => vec![kind],
        Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    let nullable = kinds.contains(&"null");
    let mut others = kinds.into_iter().filter(|kind| *kind != "null");
    let (Some(kind), None) = (others.next(), others.next()) else {
        return (VALUE.to_owned(), nullable);
    };
    let rust = match kind {
        "string" => "String".to_owned(),
        "boolean" => "bool".to_owned(),
        "integer" if schema["minimum"].as_i64().is_some_and(|min| min >= 0) => "u64".to_owned(),
        "integer" => "i64".to_owned(),
        "number" => "f64".to_owned(),
        "array" => {
            let (item, item_nullable) = rust_type(out, &format!("{name}Item"), &schema["items"]);
            if item_nullable {
                format!("Vec<Option<{item}>>")
            } else {
                format!("Vec<{item}>")
            }
        }
        "object" if has_properties(schema) => {
            let doc = schema["description"].as_str().unwrap_or("");
            emit_struct(out, name, doc, schema);
            name.to_owned()
        }
        _ => VALUE.to_owned(),
    };
    (rust, nullable)
}

fn to_pascal_case(input: &str) -> String {
    input
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                let mut s = first.to_ascii_uppercase().to_string();
                s.push_str(chars.as_str());
                s
            })
        })
        .collect()
}

fn sanitize_rust_ident(name: &str) -> String {
    let ident: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    match ident.as_str() {
        "as" | "async" | "await" | "break" | "const" | "continue" | "dyn" | "else" | "enum"
        | "extern" | "fn" | "for" | "if" | "impl" | "in" | "let" | "loop" | "match" | "mod"
        | "move" | "mut" | "pub" | "ref" | "return" | "static" | "struct" | "trait" | "type"
        | "unsafe" | "use" | "where" | "while" => format!("r#{ident}"),
        _ => ident,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn nested_objects_become_structs() {
        let schema = json!({
            "type": "object",
            "properties": {
                "type": { "type": "string" },
                "before": { "type": ["string", "null"] },
                "tabs": { "type": ["null", "array"], "items": {
                    "type": "object",
                    "properties": { "label": { "type": "string" } },
                } },
            },
            "required": ["type", "before"],
        });
        let code = generate_rust_types(&MethodDescriptor {
            name: "a.b".to_owned(),
            description: String::new(),
            input_schema: Some(schema),
            output_schema: None,
        });
        assert!(code.contains("    pub r#type: String,"), "{code}");
        // Sent as null, because it's required.
        assert!(!code.contains("is_none\")]\n    pub before"), "{code}");
        assert!(code.contains("pub tabs: Option<Vec<ABRequestTabsItem>>,"));
        assert!(code.contains("pub struct ABRequestTabsItem {\n"), "{code}");
    }

    #[test]
    fn generates_request_and_response_structs() {
        let descriptor = MethodDescriptor {
            name: "session.set_block_label".to_owned(),
            description: "Update label".to_owned(),
            input_schema: Some(json!({
                "type": "object",
                "properties": {
                    "session_id": { "type": "string" },
                    "block_id": { "type": ["string", "null"] },
                    "label": { "type": "string" }
                },
                "required": ["session_id", "label"]
            })),
            output_schema: Some(json!({
                "type": "object",
                "properties": {
                    "revision": { "type": "integer", "minimum": 0 }
                },
                "required": ["revision"]
            })),
        };

        let code = generate_rust_types(&descriptor);
        assert!(code.contains("pub struct SessionSetBlockLabelRequest"));
        assert!(code.contains("pub session_id: String,"));
        assert!(code.contains("pub block_id: Option<String>,"));
        assert!(code.contains("pub struct SessionSetBlockLabelResponse"));
        assert!(code.contains("pub revision: u64,"));
    }
}
