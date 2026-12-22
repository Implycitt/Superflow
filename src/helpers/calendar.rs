use chrono::{Datelike, NaiveDate};

pub fn get_days_in_month(year: i32, month: u32) -> Option<u32> {
    let next_month = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };

    next_month
        .and_then(|date| date.pred_opt())
        .map(|last_day| last_day.day())
}
