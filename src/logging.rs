//! Leveled log records on stderr and, when requested, in `.log/seo_optimization.log`.
//!
//! `SEO_LOG_LEVEL` selects the level and `SEO_LOG_FILE=1` turns on the file.

use std::fs::{create_dir_all, File, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Severity of one record, in increasing order.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Level {
    Debug = 10,
    Info = 20,
    Warning = 30,
    Error = 40,
    Critical = 50,
}

/// Destination and threshold for log records.
#[derive(Debug)]
pub struct Logger {
    threshold: Level,
    file: Option<File>,
}

impl Logger {
    /// Build the logger from the environment; an unwritable log file only causes a warning.
    ///
    /// Parameters: project_root - folder that receives `.log`.
    /// Returns: the configured logger.
    pub fn from_environment(project_root: &Path) -> Self {
        eprintln!("project_root={project_root:?}");
        let level = std::env::var("SEO_LOG_LEVEL").unwrap_or_default().to_uppercase();
        let threshold = match level.as_str() {
            "DEBUG" => Level::Debug,
            "WARNING" | "WARN" => Level::Warning,
            "ERROR" => Level::Error,
            "CRITICAL" | "FATAL" => Level::Critical,
            _ => Level::Info,
        };
        let mut logger = Logger { threshold, file: None };
        if std::env::var("SEO_LOG_FILE").is_ok_and(|value| !value.is_empty()) {
            let folder = project_root.join(".log");
            let opened = create_dir_all(&folder)
                .and_then(|()| OpenOptions::new().create(true).append(true).open(folder.join("seo_optimization.log")));
            match opened {
                Ok(file) => logger.file = Some(file),
                Err(error) => logger.record(Level::Warning, &format!("file logging disabled ({}): {error}", folder.display())),
            }
        }
        eprintln!("{logger:?}");
        logger
    }

    /// Write one record. It prints no entry or exit lines, because it is the output itself.
    ///
    /// Parameters: self - the logger; level - record severity; message - record text.
    /// Returns: None.
    pub fn record(&self, level: Level, message: &str) {
        if level < self.threshold {
            return;
        }
        let time = chrono::Local::now().format("%Y-%m-%d %H:%M:%S,%3f");
        let name = format!("{level:?}").to_uppercase();
        let line = format!("{time} {name:<7} seo.check_scorecards: {message}\n");
        eprint!("{line}");
        if let Some(mut file) = self.file.as_ref() {
            if let Err(error) = file.write_all(line.as_bytes()) {
                eprintln!("cannot write the log file: {error}");
            }
        }
    }
}
