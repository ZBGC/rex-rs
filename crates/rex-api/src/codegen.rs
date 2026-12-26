//! Code generator converting Rex Server API JSON Schemas into typed Rust structs.

use crate::types::MethodDescriptor;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// Generates Rust `#[derive(Serialize, Deserialize)]` request and response
/// structs from a [`MethodDescriptor`] obtained via `rex api describe`.
pub fn generate_rust_types(descriptor: &MethodDescriptor) -> String {
    let base_name = to_pascal_case(&descriptor.name);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "// Auto-generated from Rex API method `{}`",
        descriptor.name
    );

    if let Some(input) = &descriptor.input_schema {
        emit_object_struct(&mut out, &format!("{base_name}Request"), input);
        out.push('\n');
    }
    if let Some(output) = &descriptor.output_schema {
        emit_object_struct(&mut out, &format!("{base_name}Response"), output);
    }

    out
}

fn emit_object_struct(out: &mut String, struct_name: &str, schema: &Value) {
    let required: BTreeSet<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .map_or_else(BTreeSet::new, |arr| {
            arr.iter().filter_map(Value::as_str).collect()
        });

    let _ = writeln!(
        out,
        "#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]"
    );
    let _ = writeln!(out, "pub struct {struct_name} {{");

    if let Some(props) = schema.get("properties").and_then(Value::as_object) {
        for (field_name, field_schema) in props {
            let is_required = required.contains(field_name.as_str());
            let (rust_ty, nullable) = schema_to_rust_type(field_schema);
            let optional = !is_required || nullable;
            let safe_ident = sanitize_rust_ident(field_name);

            if safe_ident != *field_name {
                let _ = writeln!(out, "    #[serde(rename = \"{field_name}\")]");
            }
            if optional {
                let _ = writeln!(
                    out,
                    "    #[serde(default, skip_serializing_if = \"Option::is_none\")]"
                );
                let _ = writeln!(out, "    pub {safe_ident}: Option<{rust_ty}>,");
            } else {
                let _ = writeln!(out, "    pub {safe_ident}: {rust_ty},");
            }
        }
    }

    let _ = writeln!(out, "}}");
}

fn schema_to_rust_type(schema: &Value) -> (String, bool) {
    match schema.get("type") {
        Some(Value::String(kind)) => (primitive_type(kind, schema), false),
        Some(Value::Array(kinds)) => {
            let mut nullable = false;
            let mut primary = None;
            for item in kinds {
                if let Some(s) = item.as_str() {
                    if s == "null" {
                        nullable = true;
                    } else if primary.is_none() {
                        primary = Some(s);
                    }
                }
            }
            let ty = primary.map_or_else(
                || "serde_json::Value".to_owned(),
                |k| primitive_type(k, schema),
            );
            (ty, nullable)
        }
        _ => ("serde_json::Value".to_owned(), false),
    }
}

fn primitive_type(kind: &str, schema: &Value) -> String {
    match kind {
        "string" => "String".to_owned(),
        "boolean" => "bool".to_owned(),
        "integer" => {
            let min = schema.get("minimum").and_then(Value::as_i64);
            if min.is_some_and(|v| v >= 0) {
                "u64".to_owned()
            } else {
                "i64".to_owned()
            }
        }
        "number" => "f64".to_owned(),
        "array" => {
            let inner = schema.get("items").map_or_else(
                || "serde_json::Value".to_owned(),
                |item| schema_to_rust_type(item).0,
            );
            format!("Vec<{inner}>")
        }
        _ => "serde_json::Value".to_owned(),
    }
}

fn to_pascal_case(input: &str) -> String {
    input
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let mut s = first.to_ascii_uppercase().to_string();
                    s.push_str(chars.as_str());
                    s
                }
                None => String::new(),
            }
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
        "type" | "match" | "move" | "ref" | "mod" | "fn" | "let" | "in" | "loop" => {
            format!("r#{ident}")
        }
        _ => ident,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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
