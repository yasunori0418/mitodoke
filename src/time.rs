//! 時刻の読み書きと比較。受け付ける書式、書く書式、時刻としての比べ方をここに置く。
//! 現在時刻とローカルの UTC オフセットは引数で受け、実際の時計を読むのは `read_clock` だけにする。

use chrono::{DateTime, FixedOffset, Local, SecondsFormat, TimeDelta};

/// UTC オフセット付きの時刻。比較と等価は時刻としての前後で決まり、表記の違いを問わない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Timestamp(DateTime<FixedOffset>);

impl Timestamp {
    /// `now` より厳密に後の時刻か。`now` と同じ時刻は偽を返す。
    pub fn is_after(&self, now: &Timestamp) -> bool {
        self > now
    }

    /// 24 時間の `days` 倍だけ後の時刻。表せなければ `None` を返す。
    pub fn plus_days(&self, days: u32) -> Option<Timestamp> {
        let days = TimeDelta::days(days.into());
        self.0.checked_add_signed(days).map(Timestamp)
    }
}

/// 時刻を書くときに使う UTC オフセット。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalOffset(FixedOffset);

impl LocalOffset {
    /// UTC から東へ進んだ秒数で作る。範囲（±24 時間未満）の外なら `None` を返す。
    pub fn east_seconds(seconds: i32) -> Option<Self> {
        FixedOffset::east_opt(seconds).map(Self)
    }
}

/// 時刻を読めなかった理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TimestampError {
    /// `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形でない。
    #[error(
        "not a timestamp of the form YYYY-MM-DDTHH:MM:SS with an optional fraction and Z, +hh:mm or -hh:mm"
    )]
    Format,
    /// 形は合うが、日時として存在しない。
    #[error("not an existing date and time")]
    OutOfRange,
}

/// 時刻を読む。受け付けるのは `YYYY-MM-DDTHH:MM:SS` に任意の小数の秒と `Z` か `±hh:mm` が続く形だけである。
pub fn parse(text: &str) -> Result<Timestamp, TimestampError> {
    if !has_accepted_shape(text.as_bytes()) {
        return Err(TimestampError::Format);
    }
    DateTime::parse_from_rfc3339(text)
        .map(Timestamp)
        .map_err(|_| TimestampError::OutOfRange)
}

/// 受け付ける形かを字句で判定する。日付と時刻として存在するかは見ない。
fn has_accepted_shape(s: &[u8]) -> bool {
    let digits = |range: std::ops::Range<usize>| {
        s.get(range)
            .is_some_and(|part| part.iter().all(u8::is_ascii_digit))
    };
    let fixed = s.len() >= 19
        && digits(0..4)
        && s[4] == b'-'
        && digits(5..7)
        && s[7] == b'-'
        && digits(8..10)
        && s[10] == b'T'
        && digits(11..13)
        && s[13] == b':'
        && digits(14..16)
        && s[16] == b':'
        && digits(17..19);
    if !fixed {
        return false;
    }
    let mut rest = &s[19..];
    if let Some(after_dot) = rest.strip_prefix(b".") {
        let n = after_dot.iter().take_while(|b| b.is_ascii_digit()).count();
        if n == 0 {
            return false;
        }
        rest = &after_dot[n..];
    }
    match rest {
        b"Z" => true,
        [sign, h1, h2, b':', m1, m2] => {
            matches!(sign, b'+' | b'-') && [h1, h2, m1, m2].iter().all(|b| b.is_ascii_digit())
        }
        _ => false,
    }
}

/// 時刻を、渡された UTC オフセットを付けた秒までの形で書く。オフセットがゼロでも `+00:00` と書く。
pub fn write(at: &Timestamp, offset: LocalOffset) -> String {
    at.0.with_timezone(&offset.0)
        .to_rfc3339_opts(SecondsFormat::Secs, false)
}

/// 実際の時計から、現在時刻とローカルの UTC オフセットを読む。時間帯の情報が無い環境では `+00:00` になる。
pub fn read_clock() -> (Timestamp, LocalOffset) {
    let now = Local::now().fixed_offset();
    (Timestamp(now), LocalOffset(*now.offset()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> Timestamp {
        parse(text).unwrap()
    }

    #[test]
    fn parse_accepts_seconds_fraction_zulu_and_offsets() {
        for text in [
            "2026-11-23T13:45:23+09:00",
            "2026-11-23T13:45:23.123+09:00",
            "2026-11-23T04:45:23.123456789Z",
            "2026-11-23T04:45:23Z",
            "2026-11-23T13:45:23-03:30",
            "2026-11-23T04:45:23-00:00",
            "2026-12-31T23:59:60Z",
        ] {
            assert!(parse(text).is_ok(), "{text}");
        }
        assert_eq!(
            at("2026-11-23T04:45:23-00:00"),
            at("2026-11-23T04:45:23+00:00")
        );
    }

    #[test]
    fn parse_rejects_other_shapes_as_format() {
        for text in [
            "2026-11-23T13:45:23",
            "2026-11-23T13:45:23+0900",
            "2026-11-23T13:45:23+09",
            "2026-11-23T13:45+09:00",
            "20261123T134523+0900",
            "2026-11-23 13:45:23+09:00",
            "2026-11-23t13:45:23+09:00",
            "2026-11-23T13:45:23z",
            " 2026-11-23T13:45:23+09:00",
            "2026-11-23T13:45:23+09:00 ",
            "2026-11-23",
            "2026-11-23T13:45:23.+09:00",
            "+12026-11-23T13:45:23+09:00",
            "",
        ] {
            assert_eq!(parse(text), Err(TimestampError::Format), "{text:?}");
        }
    }

    #[test]
    fn parse_rejects_nonexistent_date_times_as_out_of_range() {
        for text in [
            "2026-02-30T00:00:00+09:00",
            "2026-11-23T24:00:00+09:00",
            "2026-11-23T13:45:23+24:00",
            "2026-11-23T13:45:23+09:60",
        ] {
            assert_eq!(parse(text), Err(TimestampError::OutOfRange), "{text}");
        }
    }

    #[test]
    fn only_strictly_later_than_now_is_after() {
        let now = at("2026-12-14T12:00:00+09:00");

        assert!(!at("2026-12-14T12:00:00+09:00").is_after(&now));
        assert!(!at("2026-12-14T03:00:00Z").is_after(&now));
        assert!(at("2026-12-14T12:00:01+09:00").is_after(&now));
        assert!(!at("2026-12-14T11:59:59+09:00").is_after(&now));
    }

    #[test]
    fn compares_as_instants_across_offsets() {
        let tokyo = at("2026-12-14T09:00:00+09:00");
        let utc = at("2026-12-14T01:00:00Z");

        assert!("2026-12-14T09:00:00+09:00" > "2026-12-14T01:00:00Z");
        assert!(tokyo < utc);
        assert_eq!([utc, tokyo].iter().max(), Some(&utc));
        assert_eq!(at("2026-12-14T00:00:00Z"), tokyo);
        assert_eq!(at("2026-12-13T20:30:00-03:30"), tokyo);
    }

    #[test]
    fn plus_days_adds_whole_days_or_none_when_out_of_range() {
        let start = at("2026-12-14T23:30:00.5+09:00");

        assert_eq!(start.plus_days(0), Some(start));
        assert_eq!(
            start.plus_days(90),
            Some(at("2027-03-14T14:30:00.5Z")),
            "across a month and a year"
        );
        assert_eq!(
            at("2028-02-28T00:00:00Z").plus_days(1),
            Some(at("2028-02-29T00:00:00Z"))
        );
        assert_eq!(start.plus_days(u32::MAX), None);
    }

    #[test]
    fn write_uses_given_offset_to_seconds() {
        let instant = at("2026-11-23T04:45:23.987Z");
        let offset = |seconds| LocalOffset::east_seconds(seconds).unwrap();

        assert_eq!(
            write(&instant, offset(9 * 3600)),
            "2026-11-23T13:45:23+09:00"
        );
        assert_eq!(write(&instant, offset(0)), "2026-11-23T04:45:23+00:00");
        assert_eq!(
            write(&instant, offset(-(3 * 3600 + 1800))),
            "2026-11-23T01:15:23-03:30"
        );
        assert_eq!(LocalOffset::east_seconds(24 * 3600), None);
    }

    #[test]
    fn written_clock_reads_back() {
        let (now, offset) = read_clock();

        let written = write(&now, offset);

        assert!(parse(&written).is_ok(), "{written}");
    }
}
