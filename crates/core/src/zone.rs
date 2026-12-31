//! The time zone everything in Riwaq follows: the computer's own, or one that was chosen by its name.
use chrono::{DateTime, FixedOffset, Local, Utc};

/// Now, in the zone called `name`, such as "Asia/Dhaka". Without a name, or with one nobody knows, it is the computer's own.
pub fn now(name: &str) -> DateTime<FixedOffset> {
    match name.parse::<chrono_tz::Tz>() {
        Ok(z) if !name.is_empty() => Utc::now().with_timezone(&z).fixed_offset(),
        _ => Local::now().fixed_offset(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_zone_has_its_own_clock() {
        let off = |n| now(n).offset().local_minus_utc() / 60;
        assert_eq!((off("Asia/Dhaka"), off("Asia/Kolkata")), (360, 330));
        assert!([0, 60].contains(&off("Europe/London")));
        assert_eq!(off(""), off("Nowhere/Land"));
        assert_eq!(off(""), Local::now().offset().local_minus_utc() / 60);
    }
}
