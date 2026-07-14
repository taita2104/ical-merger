use serde::Deserialize;

use crate::lib::error::{Error, Result};

const DEFAULT_GENERIC_SUMMARY: &str = "Busy";
const DEFAULT_BLOCKER_SUMMARY: &str = "Blocked";

/// How much of a calendar gets published in the merged output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visibility {
    /// Events are published unchanged.
    Full,

    /// Events keep their own times, but every detail is replaced by a fixed summary.
    Generic(String),

    /// Overlapping events are collapsed into opaque busy blocks.
    Blocker(String),
}

impl Visibility {
    fn parse(visibility: &str) -> Result<Self> {
        let (kind, label) = match visibility.split_once(':') {
            Some((kind, label)) => (kind.trim(), label.trim()),
            None => (visibility.trim(), ""),
        };

        let label_or = |default: &str| match label.is_empty() {
            true => default.to_string(),
            false => label.to_string(),
        };

        match kind.to_lowercase().as_str() {
            "full" => Ok(Visibility::Full),
            "generic" => Ok(Visibility::Generic(label_or(DEFAULT_GENERIC_SUMMARY))),
            "blocker" => Ok(Visibility::Blocker(label_or(DEFAULT_BLOCKER_SUMMARY))),
            _ => Err(Error::Config(format!(
                "unknown visibility {visibility:?}, expected `full`, `generic[:label]` or `blocker[:label]`"
            ))),
        }
    }
}

/// A single calendar to fetch, together with how much of it may be published.
#[derive(Debug, Clone)]
pub struct CalendarSource {
    pub url: String,
    pub visibility: Visibility,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub urls: Vec<String>,

    #[serde(default = "default_tz_offsets")]
    pub tz_offsets: Vec<i64>,

    #[serde(default = "default_host")]
    pub host: String,

    #[serde(default = "default_port")]
    pub port: u32,

    #[serde(default = "default_hide_details")]
    pub hide_details: bool,

    #[serde(default = "default_future_days_limit")]
    pub future_days_limit: Option<u32>,
}

impl Config {
    /// Splits every `URLS` entry into the url itself and its optional `|visibility` suffix,
    /// e.g. `https://example.com/a.ics|generic:Work`.
    pub fn sources(&self) -> Result<Vec<CalendarSource>> {
        self.urls
            .iter()
            .map(|entry| {
                let (url, visibility) = match entry.split_once('|') {
                    Some((url, visibility)) => (url, Visibility::parse(visibility)?),
                    None => (entry.as_str(), self.default_visibility()),
                };

                Ok(CalendarSource {
                    url: url.trim().to_string(),
                    visibility,
                })
            })
            .collect()
    }

    /// Applies to the entries of `URLS` that carry no `|visibility` suffix.
    fn default_visibility(&self) -> Visibility {
        match self.hide_details {
            true => Visibility::Blocker(DEFAULT_BLOCKER_SUMMARY.to_string()),
            false => Visibility::Full,
        }
    }
}

fn default_port() -> u32 {
    3000
}

fn default_host() -> String {
    "0.0.0.0".into()
}

fn default_hide_details() -> bool {
    true
}

fn default_tz_offsets() -> Vec<i64> {
    Vec::new()
}

fn default_future_days_limit() -> Option<u32> {
    None
}
