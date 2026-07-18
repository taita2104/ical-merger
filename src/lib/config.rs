use regex::Regex;
use serde::Deserialize;

use crate::lib::error::{Error, Result};

const DEFAULT_GENERIC_SUMMARY: &str = "Busy";
const DEFAULT_BLOCKER_SUMMARY: &str = "Blocked";

/// Separates the words inside a single `exclude:` option. Not a comma, because commas already
/// separate the entries of `URLS`.
const EXCLUDE_WORD_SEPARATOR: char = ';';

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

/// A single calendar to fetch, together with how it should be transformed before merging.
#[derive(Debug, Clone)]
pub struct CalendarSource {
    pub url: String,
    pub visibility: Visibility,

    /// Events whose summary matches are dropped. `None` means "keep everything".
    pub exclude: Option<Regex>,
}

/// Builds a case-sensitive, whole-word matcher from a list of plain words, e.g. `["NO", "FERIE"]`
/// becomes `\b(?:NO|FERIE)\b`. The word boundaries are what make `NO RICKY` match while
/// `biandronNO` does not, and each word is escaped so regex metacharacters in it are taken
/// literally. Returns `None` when there is nothing to exclude.
fn build_exclude_regex(words: &[String]) -> Result<Option<Regex>> {
    if words.is_empty() {
        return Ok(None);
    }

    let alternation = words
        .iter()
        .map(|word| regex::escape(word))
        .collect::<Vec<_>>()
        .join("|");

    let regex = Regex::new(&format!(r"\b(?:{alternation})\b"))
        .map_err(|e| Error::Config(format!("cannot build exclude pattern: {e}")))?;

    Ok(Some(regex))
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
    /// Parses every `URLS` entry. An entry is the url followed by `|`-separated options,
    /// each of which is either a visibility (`full`, `generic[:label]`, `blocker[:label]`)
    /// or an `exclude:word1;word2` list, in any order. For example
    /// `https://example.com/a.ics|generic:Work|exclude:NO;FERIE`.
    pub fn sources(&self) -> Result<Vec<CalendarSource>> {
        self.urls.iter().map(|entry| self.parse_source(entry)).collect()
    }

    fn parse_source(&self, entry: &str) -> Result<CalendarSource> {
        let mut segments = entry.split('|');

        // `split` always yields at least one element, so the url is never missing.
        let url = segments.next().unwrap().trim().to_string();

        let mut visibility: Option<Visibility> = None;
        let mut exclude_words: Vec<String> = Vec::new();

        for segment in segments {
            let segment = segment.trim();

            if let Some(words) = segment.strip_prefix("exclude:") {
                exclude_words.extend(
                    words
                        .split(EXCLUDE_WORD_SEPARATOR)
                        .map(str::trim)
                        .filter(|word| !word.is_empty())
                        .map(String::from),
                );
            } else if visibility.is_some() {
                return Err(Error::Config(format!(
                    "calendar {url:?} has more than one visibility"
                )));
            } else {
                visibility = Some(Visibility::parse(segment)?);
            }
        }

        Ok(CalendarSource {
            url,
            visibility: visibility.unwrap_or_else(|| self.default_visibility()),
            exclude: build_exclude_regex(&exclude_words)?,
        })
    }

    /// Applies to the entries of `URLS` that carry no explicit visibility.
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
