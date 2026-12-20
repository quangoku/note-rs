//! The "created" label shown in a note's bottom-left corner.

use time::{OffsetDateTime, UtcOffset};

/// The local time zone, read once at startup. Falls back to UTC when the
/// platform can't tell.
pub fn local_offset() -> UtcOffset {
    UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC)
}

pub fn now_unix() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

/// "Just now" for the first minute, then "Today", "Yesterday",
/// "dd/mm" this year, and "dd/mm/yyyy" before that.
pub fn created_label(created_at: i64, now: i64, offset: UtcOffset) -> String {
    if (0..60).contains(&(now - created_at)) {
        return "Just now".to_owned();
    }
    let (Ok(created), Ok(today)) = (
        OffsetDateTime::from_unix_timestamp(created_at),
        OffsetDateTime::from_unix_timestamp(now),
    ) else {
        return String::new();
    };
    let created = created.to_offset(offset).date();
    let today = today.to_offset(offset).date();

    if created == today {
        "Today".to_owned()
    } else if today.previous_day() == Some(created) {
        "Yesterday".to_owned()
    } else if created.year() == today.year() {
        format!("{:02}/{:02}", created.day(), u8::from(created.month()))
    } else {
        format!(
            "{:02}/{:02}/{}",
            created.day(),
            u8::from(created.month()),
            created.year()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-12-20 10:00:00 UTC
    const NOW: i64 = 1_797_760_800;
    const HOUR: i64 = 3_600;
    const DAY: i64 = 24 * HOUR;

    #[test]
    fn labels() {
        let utc = UtcOffset::UTC;
        assert_eq!(created_label(NOW - 5, NOW, utc), "Just now");
        assert_eq!(created_label(NOW - 2 * HOUR, NOW, utc), "Today");
        assert_eq!(created_label(NOW - DAY, NOW, utc), "Yesterday");
        assert_eq!(created_label(NOW - 5 * DAY, NOW, utc), "15/12");
        assert_eq!(created_label(NOW - 365 * DAY, NOW, utc), "20/12/2025");
    }

    #[test]
    fn uses_local_day_boundaries() {
        // 2026-12-19 20:00 UTC is already 2026-12-20 03:00 in Vietnam (UTC+7).
        let vietnam = UtcOffset::from_hms(7, 0, 0).unwrap();
        let created = NOW - 14 * HOUR;
        assert_eq!(created_label(created, NOW, UtcOffset::UTC), "Yesterday");
        assert_eq!(created_label(created, NOW, vietnam), "Today");
    }
}
