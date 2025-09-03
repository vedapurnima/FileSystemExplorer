use chrono::{DateTime, Local};
use std::time::SystemTime;

pub fn format(st: SystemTime) -> String {
    let datetime: DateTime<Local> = st.into();
    datetime.format("%Y-%m-%d %H:%M:%S").to_string()
}
