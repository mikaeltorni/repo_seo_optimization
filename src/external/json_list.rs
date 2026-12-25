//! Reading JSON lists.

use serde_json::Value;
use std::path::Path;

/// Read a JSON list and report file or syntax errors.
///
/// Parameters: path - input file; label - check name; artifact - kind of file.
/// Returns: the list, or the input problem.
pub fn read_json_list(path: &Path, label: &str, artifact: &str) -> Result<Vec<Value>, String> {
    eprintln!("path={path:?}, label={label}, artifact={artifact}");
    let shown = path.display();
    let parsed = std::fs::read(path)
        .map_err(|error| error.to_string())
        .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|error| error.to_string()));
    let result = match parsed {
        Ok(Value::Array(entries)) => Ok(entries),
        Ok(_) => Err(format!("{label}: expected a JSON list in {shown}")),
        Err(error) => Err(format!("{label}: cannot read {artifact} {shown}: {error}")),
    };
    eprintln!("{result:?}");
    result
}

/// Read a field that must hold non-empty text.
///
/// Parameters: value - JSON value, normally an object; field - field name.
/// Returns: the text, or `None` when it is absent, empty or not text.
pub fn text_field<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    eprintln!("value={value}, field={field}");
    let text = value.get(field).and_then(Value::as_str).filter(|text| !text.is_empty());
    eprintln!("{text:?}");
    text
}
