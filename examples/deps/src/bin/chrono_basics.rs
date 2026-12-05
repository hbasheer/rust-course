use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc, Weekday};

fn main() {
    let launch: DateTime<Utc> = Utc.with_ymd_and_hms(2026, 3, 14, 9, 30, 0).unwrap(); // a fixed time, so the output is stable
    println!("rfc3339: {}", launch.to_rfc3339());
    println!("formatted: {}", launch.format("%Y-%m-%d %H:%M"));
    println!("weekday: {:?}, day of year: {}", launch.weekday(), launch.ordinal());

    let later = launch + Duration::days(30) + Duration::hours(2);
    println!("30 days and 2 hours later: {later}");
    println!("difference in hours: {}", (later - launch).num_hours());

    let parsed = DateTime::parse_from_rfc3339("2026-12-31T23:59:00+03:00").unwrap();
    println!("parsed with offset: {parsed}, in UTC: {}", parsed.with_timezone(&Utc));

    let d = NaiveDate::parse_from_str("06/12/2026", "%d/%m/%Y").unwrap(); // a date with no time zone
    println!("naive date: {d}, is saturday: {}", d.weekday() == Weekday::Sat);
    println!("unix timestamp: {}", launch.timestamp());
    println!("back from timestamp: {}", DateTime::from_timestamp(1_800_000_000, 0).unwrap());
    let _now = Utc::now(); // the current time, different on every run
}
