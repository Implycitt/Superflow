#![allow(unused)] // this is added for now since the fields are probably useful but I don't want lint to whine

use chrono::{self, Datelike, Local, NaiveDate};

use crate::helpers::calendar::get_days_in_month;

#[derive(Clone, PartialEq)]
pub struct CalendarMonth {
    pub grid: Vec<Option<i32>>,
    pub year: i32,
    pub month: u32,
    pub first_day: NaiveDate,
    pub days_in_month: i32,
    pub start_offset: usize,
}

impl CalendarMonth {
    pub fn new(year: i32, month: u32) -> Self {
        let mut grid = Vec::new();

        let first_day = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
        let days_in_month = get_days_in_month(year, month).unwrap() as i32;
        let start_offset = first_day.weekday().num_days_from_monday() as usize;

        grid.extend(std::iter::repeat_n(None, start_offset));
        grid.extend((1..=days_in_month).map(Some));

        Self {
            grid,
            year,
            month,
            first_day,
            days_in_month,
            start_offset,
        }
    }
}

impl Default for CalendarMonth {
    fn default() -> Self {
        let now = Local::now();
        Self::new(now.year(), now.month())
    }
}

// This implementation needs to be completed for the week view
pub struct CalendarWeek {
    grid: Vec<Option<i32>>,
    year: i32,
    month: u32,
    week: Option<i32>, // unsure for now, revisit
    first_day: NaiveDate,
    days_in_month: i32,
    start_offset: u32,
}
