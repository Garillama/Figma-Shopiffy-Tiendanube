//! Parser JSON tolerante para archivos de temas Shopify/Tiendanube:
//! ignora comentarios `//` y `/* */` y comas finales antes de `}` o `]`.

use serde_json::Value;

pub fn sanitize_json(raw: &str) -> String {
    let chars: Vec<char> = raw.trim_start_matches('\u{feff}').chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    while i < chars.len() {
        let c = chars[i];
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            continue;
        }
        if c == ',' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && (chars[j] == '}' || chars[j] == ']') {
                i += 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

pub fn parse_json_tolerant(raw: &str) -> Option<Value> {
    serde_json::from_str(&sanitize_json(raw)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments_and_trailing_commas_outside_strings() {
        let raw = r#"
        /* header */
        {
          // comment
          "name": "Valor, con coma",
          "list": [1, 2,],
          "nested": { "a": true, },
        }
        "#;
        let value = parse_json_tolerant(raw).unwrap();
        assert_eq!(value["name"], "Valor, con coma");
        assert_eq!(value["list"].as_array().unwrap().len(), 2);
        assert_eq!(value["nested"]["a"], true);
    }
}
