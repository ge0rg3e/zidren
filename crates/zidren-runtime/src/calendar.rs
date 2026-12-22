use crate::Value::{self, Bool, List, Num, Object, Text};
use chrono::{Datelike, Days, Months, NaiveDate, Utc};

fn parse(iso: &str) -> Result<NaiveDate, String> {
    if iso.is_empty() {
        Ok(Utc::now().date_naive())
    } else {
        NaiveDate::parse_from_str(iso, "%Y-%m-%d")
            .ok()
            .filter(|day| day.to_string() == iso && day.year() >= 1)
            .ok_or_else(|| "Expected a date in YYYY-MM-DD format".into())
    }
}

pub(super) fn days(iso: &str) -> Result<Value, String> {
    Ok(Num(parse(iso)?.to_epoch_days().into()))
}

pub(super) fn month(iso: &str, offset: i64) -> Result<Value, String> {
    let today = Utc::now().date_naive();
    let base = parse(iso)?;
    let first = base.with_day(1).unwrap();
    let delta = Months::new(
        offset
            .unsigned_abs()
            .try_into()
            .map_err(|_| "Invalid month offset")?,
    );
    let first = if offset < 0 {
        first.checked_sub_months(delta)
    } else {
        first.checked_add_months(delta)
    }
    .filter(|date| (1..=9999).contains(&date.year()))
    .ok_or("Invalid month offset")?;
    let mut days = Vec::new();
    for index in 0..31 {
        let day = first.checked_add_days(Days::new(index)).unwrap();
        if day.month() != first.month() {
            break;
        }
        days.push(Object(
            [
                ("iso".into(), Text(day.to_string())),
                ("number".into(), Num(day.day().into())),
                ("today".into(), Bool(day == today)),
            ]
            .into(),
        ));
    }
    Ok(Object(
        [
            ("label".into(), Text(first.format("%B %Y").to_string())),
            (
                "start".into(),
                Num(first.weekday().number_from_monday().into()),
            ),
            ("days".into(), List(days)),
        ]
        .into(),
    ))
}

#[test]
fn months_cross_years_and_include_leap_days() {
    let Object(feb) = month("2023-12-31", 2).unwrap() else {
        unreachable!()
    };
    assert_eq!(feb["label"], Text("February 2024".into()));
    assert_eq!(feb["start"], Num(4));
    let List(entries) = &feb["days"] else {
        unreachable!()
    };
    assert_eq!(entries.len(), 29);
    assert_eq!(month("2024-03-01", -1).unwrap(), Object(feb));
    assert!(month("2023-02-29", 0).is_err());
    assert_eq!(days("1970-01-01").unwrap(), Num(0));
    assert!(month("", i64::MIN).is_err());
}
