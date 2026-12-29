//! Reads and writes the scalars `Date`, `DateTime` and `Time` in the form of RFC 3339.
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, SecondsFormat};

/// Reads a date such as `2024-02-29`. `None` if there is no such day or if it is written in another way.
pub fn parse_date(text: &str) -> Option<NaiveDate> {
    let date: NaiveDate = text.parse().ok()?;
    // chrono also reads `2024-2-9`, and years that do not have four digits.
    (text.len() == 10 && date.to_string() == text).then_some(date)
}

/// Reads a date and time with an offset, such as `2024-02-29T10:15:30+01:00`.
pub fn parse_date_time(text: &str) -> Option<DateTime<FixedOffset>> {
    DateTime::parse_from_rfc3339(text).ok()
}

/// Writes a date and time with exactly three decimals of the seconds.
pub(crate) fn format_date_time(date_time: &DateTime<FixedOffset>) -> String {
    date_time.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Reads a time of day with an offset, such as `10:15:30+01:00`.
pub fn parse_time(text: &str) -> Option<(NaiveTime, FixedOffset)> {
    // chrono only reads times that belong to a date.
    let date_time = parse_date_time(&format!("1970-01-01T{text}"))?;
    Some((date_time.time(), *date_time.offset()))
}

/// Writes a time of day with its offset, where `Z` stands for UTC. The decimals of the seconds do not end with zeros.
pub fn format_time(time: &NaiveTime, offset: &FixedOffset) -> String {
    let time = time.to_string();
    let time = if time.contains('.') { time.trim_end_matches('0') } else { &time };
    match offset.local_minus_utc() {
        0 => format!("{time}Z"),
        _ => format!("{time}{offset}"),
    }
}
