//! Checks for one scorecard: sections, arithmetic and round history.

use crate::pyformat::short_number;
use regex::Regex;

/// Sections every scorecard must retain, per AGENTS.md.
const REQUIRED_SECTIONS: [&str; 6] = [
    "## Keyword model",
    "## Criteria",
    "## Not applicable",
    "## Penalties",
    "## Pending user actions",
    "## Round history",
];

/// Compiled patterns, shared by every scorecard in one run.
pub struct Patterns {
    headline: Regex,
    canonical: Regex,
    history: Regex,
}

/// The numbers on a scorecard's `- Round:` line.
#[derive(Debug)]
struct Headline {
    round: u64,
    total: f64,
    earned: f64,
    maximum: f64,
    penalty: f64,
}

impl Patterns {
    /// Compile the scorecard patterns.
    ///
    /// Parameters: none.
    /// Returns: the patterns.
    pub fn new() -> Self {
        eprintln!("parameters=none");
        let patterns = Patterns {
            headline: Regex::new(
                r"(?m)^- Round:\s*([0-9]+)\s+Date:\s*[0-9]{4}-[0-9]{2}-[0-9]{2}\s+Score:\s*([0-9.]+)/100\s*\(\s*([0-9.]+)/([0-9.]+) raw,\s*([0-9.]+) penalt",
            )
            .expect("valid pattern"),
            canonical: Regex::new(r"(?m)^- Canonical URL:\s*<([^>]+)>").expect("valid pattern"),
            history: Regex::new(
                r"(?m)^\|\s*([0-9]+)\s*\|\s*[0-9]{4}-[0-9]{2}-[0-9]{2}\s*\|\s*([0-9.]+)/100\s*\|",
            )
            .expect("valid pattern"),
        };
        eprintln!("<patterns>");
        patterns
    }

    /// Read the headline numbers.
    ///
    /// Parameters: self - the patterns; text - scorecard text.
    /// Returns: the numbers, or `None` when the line is missing or a number is malformed.
    fn read_headline(&self, text: &str) -> Option<Headline> {
        eprintln!("self=<patterns>, text={} bytes", text.len());
        let found = self.headline.captures(text)?;
        let headline = Headline {
            round: found[1].parse().ok()?,
            total: found[2].parse().ok()?,
            earned: found[3].parse().ok()?,
            maximum: found[4].parse().ok()?,
            penalty: found[5].parse().ok()?,
        };
        eprintln!("{headline:?}");
        Some(headline)
    }
}

/// Check one scorecard's sections, arithmetic, and round history.
///
/// Parameters: patterns - compiled patterns; name - scorecard file name; text - its contents;
///     canonical_url - URL the registry records, or `None` to skip that comparison.
/// Returns: the problems found.
pub fn check_scorecard(patterns: &Patterns, name: &str, text: &str, canonical_url: Option<&str>) -> Vec<String> {
    eprintln!("patterns=<patterns>, name={name}, text={} bytes, canonical_url={canonical_url:?}", text.len());
    let mut problems = Vec::new();
    for section in REQUIRED_SECTIONS {
        if !text.contains(section) {
            problems.push(format!("{name}: missing required section '{section}'"));
        }
    }
    match (patterns.canonical.captures(text), canonical_url.filter(|url| !url.is_empty())) {
        (None, _) => problems.push(format!("{name}: missing '- Canonical URL: <...>' line")),
        (Some(found), Some(expected)) if &found[1] != expected => {
            problems.push(format!("{name}: canonical URL {} does not match registry {expected}", &found[1]));
        }
        _ => {}
    }
    match patterns.read_headline(text) {
        None => problems.push(format!(
            "{name}: headline '- Round: N Date: ... Score: ...' line is missing or malformed"
        )),
        Some(headline) => {
            problems.extend(check_arithmetic(name, text, &headline));
            problems.extend(check_history(patterns, name, text, &headline));
        }
    }
    eprintln!("{problems:?}");
    problems
}

/// Check that the criteria rows and the penalty produce the headline numbers.
///
/// Parameters: name - scorecard file name; text - its contents; headline - claimed numbers.
/// Returns: the problems found.
fn check_arithmetic(name: &str, text: &str, headline: &Headline) -> Vec<String> {
    eprintln!("name={name}, text={} bytes, headline={headline:?}", text.len());
    let mut problems = Vec::new();
    let (earned, maximum) = sum_criteria(text);
    if (earned - headline.earned).abs() > 1e-9 {
        problems.push(format!(
            "{name}: criteria scores sum to {}, headline claims {} earned",
            short_number(earned),
            short_number(headline.earned)
        ));
    }
    if (maximum - headline.maximum).abs() > 1e-9 {
        problems.push(format!(
            "{name}: criteria maxima sum to {}, headline claims {} applicable",
            short_number(maximum),
            short_number(headline.maximum)
        ));
    }
    let expected = normalized_total(headline);
    if (expected - headline.total).abs() > 0.05 {
        problems.push(format!(
            "{name}: headline total {} does not equal the normalized {}",
            short_number(headline.total),
            short_number(expected)
        ));
    }
    eprintln!("{problems:?}");
    problems
}

/// Calculate the 0-100 score from the raw headline numbers, rounded to one decimal.
///
/// Parameters: headline - claimed numbers.
/// Returns: the normalized score, or 0 when nothing is applicable.
fn normalized_total(headline: &Headline) -> f64 {
    eprintln!("headline={headline:?}");
    let total = if headline.maximum == 0.0 {
        0.0
    } else {
        let exact = 100.0 * (headline.earned - headline.penalty) / headline.maximum;
        format!("{exact:.1}").parse::<f64>().unwrap_or(exact).max(0.0)
    };
    eprintln!("{total}");
    total
}

/// Sum the Score and Max columns of the Criteria table, leaving out `N/A` rows.
///
/// Parameters: text - scorecard text.
/// Returns: the earned and the applicable totals.
fn sum_criteria(text: &str) -> (f64, f64) {
    eprintln!("text={} bytes", text.len());
    let table = text.find("## Criteria").map_or("", |start| &text[start..]);
    let table = &table[..table.find("## Not applicable").unwrap_or(table.len())];
    let (mut earned, mut maximum) = (0.0, 0.0);
    for row in table.lines() {
        let cells: Vec<&str> = row.trim().trim_matches('|').split('|').map(str::trim).collect();
        // A criterion ID is one capital letter followed by digits, such as A1.
        let digits = cells[0].strip_prefix(|first: char| first.is_ascii_uppercase()).unwrap_or("");
        let is_criterion = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit());
        if cells.len() < 4 || !is_criterion || ["N/A", "NA", "—"].contains(&cells[3].to_uppercase().as_str()) {
            continue;
        }
        // A row with a maximum but an unreadable score still counts toward the maximum.
        if let Ok(value) = cells[2].parse::<f64>() {
            maximum += value;
            earned += cells[3].parse::<f64>().unwrap_or(0.0);
        }
    }
    eprintln!("({earned}, {maximum})");
    (earned, maximum)
}

/// Check that the round history is contiguous and ends at the headline round.
///
/// Parameters: patterns - compiled patterns; name - scorecard file name; text - its contents;
///     headline - claimed round and total.
/// Returns: the first problem found, if any.
fn check_history(patterns: &Patterns, name: &str, text: &str, headline: &Headline) -> Option<String> {
    eprintln!("patterns=<patterns>, name={name}, text={} bytes, headline={headline:?}", text.len());
    let table = text.find("## Round history").map_or("", |start| &text[start..]);
    let rows: Vec<(u64, &str)> = patterns
        .history
        .captures_iter(table)
        .map(|row| (row[1].parse().unwrap_or(u64::MAX), row.get(2).map_or("", |score| score.as_str())))
        .collect();
    let rounds: Vec<u64> = rows.iter().map(|row| row.0).collect();
    let problem = match rows.last() {
        None => Some(format!("{name}: round history has no parseable rows")),
        Some(_) if !rounds.iter().copied().eq(1..=rounds.len() as u64) => Some(format!(
            "{name}: round history {rounds:?} is not the contiguous sequence 1..{}",
            rounds.len()
        )),
        Some((last, _)) if *last != headline.round => {
            Some(format!("{name}: headline is round {} but history ends at round {last}", headline.round))
        }
        Some((_, score)) if !score.parse::<f64>().is_ok_and(|score| (score - headline.total).abs() <= 0.05) => {
            Some(format!(
                "{name}: latest history score {score} does not match headline total {}",
                short_number(headline.total)
            ))
        }
        Some(_) => None,
    };
    eprintln!("{problem:?}");
    problem
}
