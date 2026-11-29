//! GraphQL schema introspection fetcher, parser, and operation snippet generator.

use serde_json::{json, Value};

pub const INTROSPECTION_QUERY: &str = r#"query IntrospectionQuery {
  __schema {
    queryType { name }
    mutationType { name }
    subscriptionType { name }
    types {
      kind
      name
      description
      fields(includeDeprecated: false) {
        name
        description
        args {
          name
          type { ...TypeRef }
        }
        type { ...TypeRef }
      }
      inputFields {
        name
        type { ...TypeRef }
      }
      enumValues(includeDeprecated: false) {
        name
      }
    }
  }
}

fragment TypeRef on __Type {
  kind
  name
  ofType {
    kind
    name
    ofType {
      kind
      name
      ofType {
        kind
        name
      }
    }
  }
}"#;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphqlFieldArg {
    pub name: String,
    pub type_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphqlField {
    pub name: String,
    pub return_type: String,
    pub description: String,
    pub args: Vec<GraphqlFieldArg>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphqlType {
    pub kind: String,
    pub name: String,
    pub description: String,
    pub fields: Vec<GraphqlField>,
    pub enum_values: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphqlSchema {
    pub query_type: Option<String>,
    pub mutation_type: Option<String>,
    pub subscription_type: Option<String>,
    pub types: Vec<GraphqlType>,
}

impl GraphqlSchema {
    pub fn find_type(&self, name: &str) -> Option<&GraphqlType> {
        let base = unwrap_type_name(name);
        self.types.iter().find(|t| t.name == base)
    }

    pub fn root_fields(&self, op: &str) -> &[GraphqlField] {
        let root_name = match op {
            "query" => self.query_type.as_deref(),
            "mutation" => self.mutation_type.as_deref(),
            "subscription" => self.subscription_type.as_deref(),
            _ => None,
        };
        root_name
            .and_then(|n| self.find_type(n))
            .map(|t| t.fields.as_slice())
            .unwrap_or(&[])
    }
}

pub fn unwrap_type_name(t: &str) -> &str {
    t.trim().trim_matches(|c| c == '[' || c == ']' || c == '!')
}

fn format_type_ref(v: &Value) -> String {
    let kind = v.get("kind").and_then(|x| x.as_str()).unwrap_or("");
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
    if !name.is_empty() {
        return name.to_string();
    }
    if let Some(inner) = v.get("ofType") {
        let inner_str = format_type_ref(inner);
        return match kind {
            "NON_NULL" => format!("{inner_str}!"),
            "LIST" => format!("[{inner_str}]"),
            _ => inner_str,
        };
    }
    "Unknown".to_string()
}

pub fn parse_introspection_json(json_str: &str) -> Result<GraphqlSchema, String> {
    let root: Value =
        serde_json::from_str(json_str.trim()).map_err(|e| format!("Invalid JSON: {e}"))?;
    if let Some(errs) = root.get("errors").and_then(|e| e.as_array()) {
        if let Some(msg) = errs
            .first()
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
        {
            return Err(format!("GraphQL error: {msg}"));
        }
    }
    let schema = root
        .pointer("/data/__schema")
        .or_else(|| root.get("__schema"))
        .ok_or_else(|| "Response does not contain data.__schema".to_string())?;

    let query_type = schema
        .pointer("/queryType/name")
        .and_then(|v| v.as_str())
        .map(String::from);
    let mutation_type = schema
        .pointer("/mutationType/name")
        .and_then(|v| v.as_str())
        .map(String::from);
    let subscription_type = schema
        .pointer("/subscriptionType/name")
        .and_then(|v| v.as_str())
        .map(String::from);

    let mut types = Vec::new();
    if let Some(arr) = schema.get("types").and_then(|t| t.as_array()) {
        for ty in arr {
            let name = ty.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.is_empty() || name.starts_with("__") {
                continue;
            }
            let kind = ty
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or("OBJECT")
                .to_string();
            let description = ty
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();

            let mut fields = Vec::new();
            let field_arr = ty
                .get("fields")
                .and_then(|f| f.as_array())
                .or_else(|| ty.get("inputFields").and_then(|f| f.as_array()));
            if let Some(f_arr) = field_arr {
                for f in f_arr {
                    let fname = f.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    if fname.is_empty() {
                        continue;
                    }
                    let fdesc = f
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let return_type = f
                        .get("type")
                        .map(format_type_ref)
                        .unwrap_or_else(|| "Unknown".into());
                    let mut args = Vec::new();
                    if let Some(a_arr) = f.get("args").and_then(|a| a.as_array()) {
                        for a in a_arr {
                            if let Some(aname) = a.get("name").and_then(|v| v.as_str()) {
                                let atype = a
                                    .get("type")
                                    .map(format_type_ref)
                                    .unwrap_or_else(|| "String".into());
                                args.push(GraphqlFieldArg {
                                    name: aname.to_string(),
                                    type_name: atype,
                                });
                            }
                        }
                    }
                    fields.push(GraphqlField {
                        name: fname.to_string(),
                        return_type,
                        description: fdesc,
                        args,
                    });
                }
            }

            let mut enum_values = Vec::new();
            if let Some(e_arr) = ty.get("enumValues").and_then(|e| e.as_array()) {
                for ev in e_arr {
                    if let Some(ename) = ev.get("name").and_then(|v| v.as_str()) {
                        enum_values.push(ename.to_string());
                    }
                }
            }

            types.push(GraphqlType {
                kind,
                name: name.to_string(),
                description,
                fields,
                enum_values,
            });
        }
    }

    Ok(GraphqlSchema {
        query_type,
        mutation_type,
        subscription_type,
        types,
    })
}

/// Build an executable GraphQL operation + JSON variables snippet for a root field.
pub fn build_operation_snippet(
    op_kind: &str,
    field: &GraphqlField,
    schema: &GraphqlSchema,
) -> (String, String) {
    let mut op_name: String = field
        .name
        .chars()
        .enumerate()
        .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
        .collect();
    if op_name.is_empty() {
        op_name = "Operation".into();
    }

    let var_defs = if field.args.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = field
            .args
            .iter()
            .map(|a| format!("${}: {}", a.name, a.type_name))
            .collect();
        format!("({})", parts.join(", "))
    };

    let arg_pass = if field.args.is_empty() {
        String::new()
    } else {
        let parts: Vec<String> = field
            .args
            .iter()
            .map(|a| format!("{}: ${}", a.name, a.name))
            .collect();
        format!("({})", parts.join(", "))
    };

    let selection = if let Some(ret_ty) = schema.find_type(&field.return_type) {
        let scalar_fields: Vec<&str> = ret_ty
            .fields
            .iter()
            .filter(|sub| {
                let base = unwrap_type_name(&sub.return_type);
                matches!(base, "ID" | "String" | "Int" | "Float" | "Boolean")
                    || schema
                        .find_type(base)
                        .is_some_and(|t| matches!(t.kind.as_str(), "SCALAR" | "ENUM"))
            })
            .take(6)
            .map(|sub| sub.name.as_str())
            .collect();
        if scalar_fields.is_empty() {
            String::new()
        } else {
            format!(" {{\n    {}\n  }}", scalar_fields.join("\n    "))
        }
    } else {
        String::new()
    };

    let query = format!(
        "{op_kind} {op_name}{var_defs} {{\n  {}{arg_pass}{selection}\n}}",
        field.name
    );

    let vars_json = if field.args.is_empty() {
        "{}".to_string()
    } else {
        let mut map = serde_json::Map::new();
        for a in &field.args {
            let base = unwrap_type_name(&a.type_name);
            let default_val = match base {
                "Int" => json!(0),
                "Float" => json!(0.0),
                "Boolean" => json!(false),
                _ => json!(""),
            };
            map.insert(a.name.clone(), default_val);
        }
        serde_json::to_string_pretty(&Value::Object(map)).unwrap_or_else(|_| "{}".into())
    };

    (query, vars_json)
}

pub async fn fetch_introspection_schema(
    url: String,
    headers: Vec<(String, String)>,
) -> Result<GraphqlSchema, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("Enter a GraphQL endpoint URL first.".into());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("HTTP client: {e}"))?;

    let mut req = client
        .post(trimmed)
        .header("Content-Type", "application/json")
        .json(&json!({ "query": INTROSPECTION_QUERY }));

    for (k, v) in headers {
        let kt = k.trim();
        if !kt.is_empty() && !kt.eq_ignore_ascii_case("content-type") {
            req = req.header(kt, v);
        }
    }

    let resp = req.send().await.map_err(|e| format!("Request failed: {e}"))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Read body failed: {e}"))?;
    if !status.is_success() {
        return Err(format!("HTTP {status}: {}", text.chars().take(160).collect::<String>()));
    }
    parse_introspection_json(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INTROSPECTION: &str = r#"{
      "data": {
        "__schema": {
          "queryType": { "name": "Query" },
          "mutationType": { "name": "Mutation" },
          "subscriptionType": null,
          "types": [
            {
              "kind": "OBJECT",
              "name": "Query",
              "description": "",
              "fields": [
                {
                  "name": "user",
                  "description": "Fetch a user by ID",
                  "args": [
                    { "name": "id", "type": { "kind": "NON_NULL", "name": null, "ofType": { "kind": "SCALAR", "name": "ID", "ofType": null } } }
                  ],
                  "type": { "kind": "OBJECT", "name": "User", "ofType": null }
                }
              ],
              "inputFields": null,
              "enumValues": null
            },
            {
              "kind": "OBJECT",
              "name": "Mutation",
              "description": "",
              "fields": [
                {
                  "name": "createUser",
                  "description": "Create user",
                  "args": [
                    { "name": "email", "type": { "kind": "NON_NULL", "name": null, "ofType": { "kind": "SCALAR", "name": "String", "ofType": null } } },
                    { "name": "age", "type": { "kind": "SCALAR", "name": "Int", "ofType": null } }
                  ],
                  "type": { "kind": "OBJECT", "name": "User", "ofType": null }
                }
              ],
              "inputFields": null,
              "enumValues": null
            },
            {
              "kind": "OBJECT",
              "name": "User",
              "description": "",
              "fields": [
                { "name": "id", "description": "", "args": [], "type": { "kind": "NON_NULL", "name": null, "ofType": { "kind": "SCALAR", "name": "ID", "ofType": null } } },
                { "name": "email", "description": "", "args": [], "type": { "kind": "SCALAR", "name": "String", "ofType": null } }
              ],
              "inputFields": null,
              "enumValues": null
            },
            {
              "kind": "OBJECT",
              "name": "__Schema",
              "description": "Built-in",
              "fields": [],
              "inputFields": null,
              "enumValues": null
            }
          ]
        }
      }
    }"#;

    #[test]
    fn parse_introspection_and_build_snippets() {
        let schema = parse_introspection_json(SAMPLE_INTROSPECTION).expect("should parse");
        assert_eq!(schema.query_type.as_deref(), Some("Query"));
        assert_eq!(schema.mutation_type.as_deref(), Some("Mutation"));
        // __Schema built-in filtered out
        assert!(schema.types.iter().all(|t| !t.name.starts_with("__")));

        let q_fields = schema.root_fields("query");
        assert_eq!(q_fields.len(), 1);
        assert_eq!(q_fields[0].args[0].type_name, "ID!");

        let (q, vars) = build_operation_snippet("query", &q_fields[0], &schema);
        assert!(q.contains("query User($id: ID!)"));
        assert!(q.contains("user(id: $id)"));
        assert!(q.contains("email"));
        assert!(vars.contains("\"id\": \"\""));

        let m_fields = schema.root_fields("mutation");
        let (mq, mvars) = build_operation_snippet("mutation", &m_fields[0], &schema);
        assert!(mq.contains("mutation CreateUser($email: String!, $age: Int)"));
        assert!(mvars.contains("\"age\": 0"));
    }
}
