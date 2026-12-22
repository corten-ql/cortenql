//! The date and time formats of the `Date`, `DateTime` and `Time` scalars, with the rules of `java.time`.

/// What was read, or why it could not be: the end of Java's message, after `could not be parsed`.
pub(crate) type Parsed<T> = Result<T, String>;

const MONTHS: [&str; 12] = [
    "JANUARY",
    "FEBRUARY",
    "MARCH",
    "APRIL",
    "MAY",
    "JUNE",
    "JULY",
    "AUGUST",
    "SEPTEMBER",
    "OCTOBER",
    "NOVEMBER",
    "DECEMBER",
];

/// A calendar date, the internal form of the `Date` scalar and the date part of `DateTime`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Date {
    year: i32,
    month: u32,
    day: u32,
}

/// A time of day with an offset from UTC, the internal form of the `Time` scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OffsetTime {
    hour: u32,
    minute: u32,
    second: u32,
    nanosecond: u32,
    /// The offset from UTC in seconds, at most 18 hours either way.
    offset_seconds: i32,
}

impl Date {
    /// Java: `DateTimeFormatter.ofPattern("yyyy-MM-dd")`. Days past the end of a month, up to the 31st,
    /// become its last day.
    pub fn parse(text: &str) -> Parsed<Self> {
        let mut scanner = Scanner::new(text);
        let mut date = scanner.date()?;
        scanner.end()?;
        if date.year < 1 {
            return Err(format!(
                ": Invalid value for YearOfEra (valid values 1 - 999999999/1000000000): {}",
                date.year
            ));
        }
        date.check()?;
        date.day = date.day.min(date.days_in_month());
        Ok(date)
    }

    /// Whether there are such a month and day, without the length of the month.
    fn check(&self) -> Parsed<()> {
        in_range("MonthOfYear", self.month, 1, 12, "12")?;
        in_range("DayOfMonth", self.day, 1, 31, "28/31")
    }

    /// The date as `yyyy-MM-dd`. Years from 10000 get a `+` sign, negative years a `-`.
    pub fn format(&self) -> String {
        let sign = match self.year {
            ..=-1 => "-",
            10_000.. => "+",
            _ => "",
        };
        format!("{sign}{:04}-{:02}-{:02}", self.year.unsigned_abs(), self.month, self.day)
    }

    /// The length of the month in this year, with leap years.
    fn days_in_month(&self) -> u32 {
        let is_leap_year = self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0);
        match self.month {
            2 if is_leap_year => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }
}

/// Java: `OffsetDateTime.parse(text, ISO_OFFSET_DATE_TIME)`.
pub(crate) fn parse_date_time(text: &str) -> Parsed<(Date, OffsetTime)> {
    let mut scanner = Scanner::new(text);
    let date = scanner.date()?;
    if !scanner.take(b't') {
        scanner.expect(b'T')?;
    }
    let time = scanner.time(true)?;
    scanner.end()?;
    date.check()?;
    let Date { year, month, day } = date;
    if day > date.days_in_month() {
        return Err(match day {
            29 => format!(": Invalid date 'February 29' as '{year}' is not a leap year"),
            _ => format!(": Invalid date '{} {day}'", MONTHS[month as usize - 1]),
        });
    }
    time.check()?;
    Ok((date, time))
}

/// Fails if a field of a date or time is too small or too large. `max_text` is how the message shows the largest
/// value.
fn in_range(field: &str, value: u32, min: u32, max: u32, max_text: &str) -> Parsed<()> {
    match (min..=max).contains(&value) {
        true => Ok(()),
        false => Err(format!(": Invalid value for {field} (valid values {min} - {max_text}): {value}")),
    }
}

/// The format of the `DateTime` scalar, which always has exactly three decimals.
pub(crate) fn format_date_time(date: &Date, time: &OffsetTime) -> String {
    let OffsetTime { hour, minute, second, nanosecond, offset_seconds } = *time;
    let milliseconds = nanosecond / 1_000_000;
    let offset = format_offset(offset_seconds / 60 * 60);
    format!("{}T{hour:02}:{minute:02}:{second:02}.{milliseconds:03}{offset}", date.format())
}

impl OffsetTime {
    /// Java: `DateTimeFormatter.ISO_OFFSET_TIME`.
    pub fn parse(text: &str) -> Parsed<Self> {
        let mut scanner = Scanner::new(text);
        let time = scanner.time(false)?;
        scanner.end()?;
        time.check()?;
        Ok(time)
    }

    /// Whether there is such a time and offset.
    fn check(&self) -> Parsed<()> {
        in_range("HourOfDay", self.hour, 0, 23, "23")?;
        in_range("MinuteOfHour", self.minute, 0, 59, "59")?;
        in_range("SecondOfMinute", self.second, 0, 59, "59")?;
        match self.offset_seconds.abs() <= 18 * 3600 {
            true => Ok(()),
            false => Err(": Zone offset not in valid range: -18:00 to +18:00".to_owned()),
        }
    }

    /// Java: `DateTimeFormatter.ISO_OFFSET_TIME`.
    pub fn format(&self) -> String {
        let fraction = if self.nanosecond == 0 {
            String::new()
        } else {
            format!(".{:09}", self.nanosecond).trim_end_matches('0').to_owned()
        };
        let offset = format_offset(self.offset_seconds);
        format!("{:02}:{:02}:{:02}{fraction}{offset}", self.hour, self.minute, self.second)
    }
}

/// `Z` for zero, otherwise `+hh:mm` or `-hh:mm`, with `:ss` when the offset has seconds.
fn format_offset(offset_seconds: i32) -> String {
    if offset_seconds == 0 {
        return "Z".to_owned();
    }
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let total = offset_seconds.unsigned_abs();
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    let seconds = if seconds == 0 { String::new() } else { format!(":{seconds:02}") };
    format!("{sign}{hours:02}:{minutes:02}{seconds}")
}

/// Reads a text from left to right. Like in Java, a text with a wrong form fails where that is, and values such as
/// month 13 are only checked once the whole text is read.
struct Scanner<'a> {
    text: &'a [u8],
    /// Everything before it is read. All of that is ASCII, so it is also Java's index.
    position: usize,
}

impl<'a> Scanner<'a> {
    fn new(text: &'a str) -> Self {
        Self { text: text.as_bytes(), position: 0 }
    }

    /// The failure for a text with a wrong form.
    fn wrong_at<T>(position: usize) -> Parsed<T> {
        Err(format!(" at index {position}"))
    }

    /// Fails if some of the text is left.
    fn end(&self) -> Parsed<()> {
        match self.position == self.text.len() {
            true => Ok(()),
            false => Err(format!(", unparsed text found at index {}", self.position)),
        }
    }

    /// Reads `expected` if it is the next byte, and says whether it was.
    fn take(&mut self, expected: u8) -> bool {
        let found = self.text.get(self.position) == Some(&expected);
        self.position += usize::from(found);
        found
    }

    /// Like `take`, but fails if it is another byte.
    fn expect(&mut self, expected: u8) -> Parsed<()> {
        match self.take(expected) {
            true => Ok(()),
            false => Self::wrong_at(self.position),
        }
    }

    /// As many digits as there are, up to `max`, with their count.
    fn digits(&mut self, max: usize) -> (u32, usize) {
        let left = &self.text[self.position..];
        let count = left.iter().take(max).take_while(|byte| byte.is_ascii_digit()).count();
        let value = left[..count].iter().fold(0, |n, digit| n * 10 + u32::from(digit - b'0'));
        self.position += count;
        (value, count)
    }

    /// Exactly two digits.
    fn two_digits(&mut self) -> Parsed<u32> {
        let start = self.position;
        match self.digits(2) {
            (value, 2) => Ok(value),
            _ => Self::wrong_at(start),
        }
    }

    /// A colon and two digits. If they are not there, nothing is read.
    fn colon_and_two_digits(&mut self) -> Option<u32> {
        let start = self.position;
        let value = self.take(b':').then(|| self.two_digits().ok()).flatten();
        if value.is_none() {
            self.position = start;
        }
        value
    }

    /// Years that do not have four digits need a sign.
    fn date(&mut self) -> Parsed<Date> {
        let start = self.position;
        let negative = self.take(b'-');
        let positive = !negative && self.take(b'+');
        let first_digit = self.position;
        let (year, count) = self.digits(9);
        if count < 4 {
            return Self::wrong_at(first_digit);
        }
        let needs_sign = count > 4;
        if positive && !needs_sign || needs_sign && !positive && !negative || negative && year == 0 {
            return Self::wrong_at(start);
        }
        self.expect(b'-')?;
        let month = self.two_digits()?;
        self.expect(b'-')?;
        let day = self.two_digits()?;
        let year = year as i32;
        Ok(Date { year: if negative { -year } else { year }, month, day })
    }

    /// Seconds and their fraction may be missing.
    fn time(&mut self, lenient_offset: bool) -> Parsed<OffsetTime> {
        let hour = self.two_digits()?;
        self.expect(b':')?;
        let minute = self.two_digits()?;
        let (mut second, mut nanosecond) = (0, 0);
        if let Some(value) = self.colon_and_two_digits() {
            second = value;
            if self.take(b'.') {
                let (fraction, count) = self.digits(9);
                nanosecond = fraction * 10u32.pow(9 - count as u32);
            }
        }
        let start = self.position;
        let Some(offset_seconds) = self.offset(lenient_offset) else { return Self::wrong_at(start) };
        Ok(OffsetTime { hour, minute, second, nanosecond, offset_seconds })
    }

    /// `Z`, `+hh:mm` or `+hh:mm:ss`. The lenient form also allows `+hh`, as Java's lenient pattern `+HH:MM:ss`
    /// does. Neither allows the minutes without a colon. The offset can be too large.
    fn offset(&mut self, lenient: bool) -> Option<i32> {
        if self.take(b'Z') || self.take(b'z') {
            return Some(0);
        }
        let negative = self.take(b'-');
        if !negative && !self.take(b'+') {
            return None;
        }
        let mut total = self.two_digits().ok().filter(|hours| *hours <= 59)? * 3600;
        for unit in [60, 1] {
            let start = self.position;
            match self.colon_and_two_digits().filter(|value| *value <= 59) {
                Some(value) => total += value * unit,
                None if unit == 60 && !lenient => return None,
                None => {
                    self.position = start;
                    break;
                }
            }
        }
        let total = total as i32;
        Some(if negative { -total } else { total })
    }
}
