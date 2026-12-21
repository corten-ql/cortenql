//! The date and time formats of the `Date`, `DateTime` and `Time` scalars, with the rules of `java.time`.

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
    pub fn parse(text: &str) -> Option<Self> {
        let mut scanner = Scanner(text.as_bytes());
        let mut date = scanner.date()?;
        if !scanner.0.is_empty() || date.year < 1 || date.day > 31 {
            return None;
        }
        date.day = date.day.min(date.days_in_month());
        Some(date)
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
pub(crate) fn parse_date_time(text: &str) -> Option<(Date, OffsetTime)> {
    let mut scanner = Scanner(text.as_bytes());
    let date = scanner.date()?;
    if date.day > date.days_in_month() || !(scanner.take(b'T') || scanner.take(b't')) {
        return None;
    }
    let time = scanner.time(true)?;
    scanner.0.is_empty().then_some((date, time))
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
    pub fn parse(text: &str) -> Option<Self> {
        let mut scanner = Scanner(text.as_bytes());
        let time = scanner.time(false)?;
        scanner.0.is_empty().then_some(time)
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

/// A cursor over the bytes that are left to parse. Each method consumes what it reads.
struct Scanner<'a>(&'a [u8]);

impl Scanner<'_> {
    /// Consumes `expected` if it is the next byte, and says whether it was.
    fn take(&mut self, expected: u8) -> bool {
        let found = self.0.first() == Some(&expected);
        if found {
            self.0 = &self.0[1..];
        }
        found
    }

    /// Like `take`, as an `Option` for use with `?`.
    fn expect(&mut self, expected: u8) -> Option<()> {
        self.take(expected).then_some(())
    }

    /// As many digits as there are, up to `max`, with their count.
    fn digits(&mut self, max: usize) -> (u32, usize) {
        let count = self.0.iter().take(max).take_while(|byte| byte.is_ascii_digit()).count();
        let value = self.0[..count].iter().fold(0, |n, digit| n * 10 + u32::from(digit - b'0'));
        self.0 = &self.0[count..];
        (value, count)
    }

    /// Exactly two digits with a value of at most `max`.
    fn two_digits(&mut self, max: u32) -> Option<u32> {
        let (value, count) = self.digits(2);
        (count == 2 && value <= max).then_some(value)
    }

    /// Does not check the day. Years that do not have four digits need a sign.
    fn date(&mut self) -> Option<Date> {
        let negative = self.take(b'-');
        let positive = !negative && self.take(b'+');
        let (year, count) = self.digits(9);
        let valid_length = if positive { count > 4 } else { count == 4 || (negative && count > 4) };
        if !valid_length || (negative && year == 0) {
            return None;
        }
        self.expect(b'-')?;
        let month = self.two_digits(12).filter(|month| *month > 0)?;
        self.expect(b'-')?;
        let day = self.two_digits(99).filter(|day| *day > 0)?;
        let year = year as i32;
        Some(Date { year: if negative { -year } else { year }, month, day })
    }

    /// Seconds and their fraction may be missing.
    fn time(&mut self, lenient_offset: bool) -> Option<OffsetTime> {
        let hour = self.two_digits(23)?;
        self.expect(b':')?;
        let minute = self.two_digits(59)?;
        let (mut second, mut nanosecond) = (0, 0);
        if self.take(b':') {
            second = self.two_digits(59)?;
            if self.take(b'.') {
                let (fraction, count) = self.digits(9);
                nanosecond = fraction * 10u32.pow(9 - count as u32);
            }
        }
        let offset_seconds = self.offset(lenient_offset)?;
        Some(OffsetTime { hour, minute, second, nanosecond, offset_seconds })
    }

    /// `Z`, `+hh:mm` or `+hh:mm:ss`. The lenient form also allows `+hh`, as Java's lenient pattern `+HH:MM:ss`
    /// does. Neither allows the minutes without a colon.
    fn offset(&mut self, lenient: bool) -> Option<i32> {
        if self.take(b'Z') || self.take(b'z') {
            return Some(0);
        }
        let negative = self.take(b'-');
        if !negative {
            self.expect(b'+')?;
        }
        let mut total = self.two_digits(18)? * 3600;
        for (index, unit) in [60, 1].into_iter().enumerate() {
            if self.take(b':') {
                total += self.two_digits(59)? * unit;
            } else if index == 0 && !lenient {
                return None;
            } else {
                break;
            }
        }
        let total = i32::try_from(total).ok().filter(|total| *total <= 18 * 3600)?;
        Some(if negative { -total } else { total })
    }
}
