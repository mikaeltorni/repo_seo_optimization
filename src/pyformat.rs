//! Value formatting that keeps report lines identical to earlier checker versions.

use serde_json::Value;

/// Quote text for a report, preferring single quotes.
///
/// Parameters: text - the text to quote.
/// Returns: the quoted text with special characters escaped.
pub fn quote(text: &str) -> String {
    eprintln!("text={text:?}");
    let mark = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut quoted = String::from(mark);
    for character in text.chars() {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            _ if character == mark => quoted.extend(['\\', character]),
            _ if character.is_ascii_control() => quoted.push_str(&format!("\\x{:02x}", character as u32)),
            _ => quoted.push(character),
        }
    }
    quoted.push(mark);
    eprintln!("{quoted}");
    quoted
}

/// Quote optional text, showing a missing value as `None`.
///
/// Parameters: text - the text or nothing.
/// Returns: the quoted text or `None`.
pub fn quote_optional(text: Option<&str>) -> String {
    eprintln!("text={text:?}");
    let quoted = text.map_or_else(|| "None".into(), quote);
    eprintln!("{quoted}");
    quoted
}

/// Format a list of names such as `['alpha', 'beta']`.
///
/// Parameters: names - the names in order.
/// Returns: the bracketed list.
pub fn quote_list(names: &[String]) -> String {
    eprintln!("names={names:?}");
    let quoted: Vec<String> = names.iter().map(|name| quote(name)).collect();
    let list = format!("[{}]", quoted.join(", "));
    eprintln!("{list}");
    list
}

/// Format a JSON value for a report.
///
/// Parameters: value - the value, or nothing when the field is absent.
/// Returns: the readable form.
pub fn quote_json(value: Option<&Value>) -> String {
    eprintln!("value={value:?}");
    let quoted = match value {
        None | Some(Value::Null) => "None".into(),
        Some(Value::Bool(true)) => "True".into(),
        Some(Value::Bool(false)) => "False".into(),
        Some(Value::Number(number)) => number.to_string(),
        Some(Value::String(text)) => quote(text),
        Some(Value::Array(items)) => {
            let items: Vec<String> = items.iter().map(|item| quote_json(Some(item))).collect();
            format!("[{}]", items.join(", "))
        }
        Some(Value::Object(fields)) => {
            let fields: Vec<String> =
                fields.iter().map(|(key, item)| format!("{}: {}", quote(key), quote_json(Some(item)))).collect();
            format!("{{{}}}", fields.join(", "))
        }
    };
    eprintln!("{quoted}");
    quoted
}

/// Format a number with at most six significant digits and no trailing zeros.
///
/// Parameters: number - the number to format.
/// Returns: the shortest matching text, for example `42.5` or `1e+06`.
pub fn short_number(number: f64) -> String {
    eprintln!("number={number}");
    let scientific = format!("{number:.5e}");
    let text = match scientific.split_once('e') {
        Some((digits, exponent)) => {
            let exponent: i32 = exponent.parse().unwrap_or(0);
            if (-4..6).contains(&exponent) {
                trim_zeros(&format!("{number:.*}", (5 - exponent) as usize))
            } else {
                let sign = if exponent < 0 { '-' } else { '+' };
                format!("{}e{sign}{:02}", trim_zeros(digits), exponent.abs())
            }
        }
        None => scientific.to_lowercase(),
    };
    eprintln!("{text}");
    text
}

/// Remove trailing zeros after a decimal point.
///
/// Parameters: digits - decimal text.
/// Returns: the shortened text.
fn trim_zeros(digits: &str) -> String {
    eprintln!("digits={digits}");
    let trimmed = if digits.contains('.') { digits.trim_end_matches('0').trim_end_matches('.') } else { digits };
    eprintln!("{trimmed}");
    trimmed.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Check number and quoting edge cases against known report text.
    ///
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn report_text_keeps_its_format() {
        eprintln!("parameters=none");
        for (number, expected) in
            [(0.0, "0"), (42.5, "42.5"), (100.0, "100"), (0.1 + 0.2, "0.3"), (1234567.0, "1.23457e+06"), (0.00001, "1e-05")]
        {
            assert_eq!(short_number(number), expected);
        }
        assert_eq!(quote("it's"), "\"it's\"");
        assert_eq!(quote("a'\"\n"), "'a\\'\"\\n'");
        assert_eq!(quote_json(Some(&json!({"a": [null, true, 1]}))), "{'a': [None, True, 1]}");
        assert_eq!(quote_optional(None), "None");
        eprintln!("None");
    }
}
