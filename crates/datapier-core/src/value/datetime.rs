//! 与原有日期输入语法兼容的校验；原始文本仍由调用方保留。

fn number(input: &mut &str, max_digits: usize) -> Option<i64> {
    *input = input.trim_start();
    let count = input
        .bytes()
        .take(max_digits)
        .take_while(u8::is_ascii_digit)
        .count();
    if count == 0 {
        return None;
    }
    let value = input[..count].parse().ok()?;
    *input = &input[count..];
    Some(value)
}

fn literal(input: &mut &str, expected: char) -> Option<()> {
    *input = input.strip_prefix(expected)?;
    Some(())
}

fn date(input: &mut &str) -> Option<()> {
    *input = input.trim_start();
    let sign = if let Some(rest) = input.strip_prefix('-') {
        *input = rest;
        -1
    } else if let Some(rest) = input.strip_prefix('+') {
        *input = rest;
        1
    } else {
        0
    };
    // 符号后不能插入空白；无符号年份最多四位。
    if sign != 0 && input.chars().next()?.is_whitespace() {
        return None;
    }
    let year = number(input, if sign == 0 { 4 } else { usize::MAX })?;
    let year = if sign < 0 { -year } else { year };
    if !(-262_143..=262_142).contains(&year) {
        return None;
    }
    literal(input, '-')?;
    let month = u8::try_from(number(input, 2)?).ok()?;
    literal(input, '-')?;
    let day = u8::try_from(number(input, 2)?).ok()?;
    time::Date::from_calendar_date(year as i32, time::Month::try_from(month).ok()?, day).ok()?;
    Some(())
}

pub(super) fn valid_date(text: &str) -> bool {
    let mut input = text;
    date(&mut input).is_some() && input.is_empty()
}

pub(super) fn valid_datetime(text: &str) -> bool {
    fn parse(mut input: &str) -> Option<()> {
        date(&mut input)?;
        input = input.trim_start();
        let hour = number(&mut input, 2)?;
        literal(&mut input, ':')?;
        let minute = number(&mut input, 2)?;
        literal(&mut input, ':')?;
        let second = number(&mut input, 2)?;
        if hour > 23 || minute > 59 || second > 60 {
            return None;
        }
        if let Some(rest) = input.strip_prefix('.') {
            let count = rest.bytes().take_while(u8::is_ascii_digit).count();
            if count == 0 {
                return None;
            }
            input = &rest[count..];
        }
        input.is_empty().then_some(())
    }
    parse(text).is_some()
}

#[cfg(test)]
mod tests {
    use super::{valid_date, valid_datetime};

    #[test]
    fn date_accepts_chrono_width_sign_whitespace_and_calendar_bounds() {
        for input in [
            "2024-2-9",
            " 2024- 2- 9",
            "+1-1-1",
            "-262143-01-01",
            "+262142-12-31",
        ] {
            assert!(valid_date(input), "{input:?}");
        }
        for input in [
            "2023-2-29",
            "2024-02-30",
            "2024-002-1",
            "10000-1-1",
            "-262144-1-1",
            "+262143-1-1",
            "+ 1-1-1",
            "2024-1-1 ",
        ] {
            assert!(!valid_date(input), "{input:?}");
        }
    }

    #[test]
    fn datetime_accepts_variable_fields_and_fractional_leap_seconds() {
        for input in [
            "2024-2-9 1:2:3",
            "2024-2-09\t1: 2: 60.123456789123",
            "2024-2-0901:02:03",
            "2024-2-9 1:2:3.0",
        ] {
            assert!(valid_datetime(input), "{input:?}");
        }
        for input in [
            "2024-2-9 24:0:0",
            "2024-2-9 1:60:0",
            "2024-2-9 1:2:61",
            "2024-2-9 1:2:3.",
            "2024-2-9 1:2:3 ",
            "2024-2-9 1:2:3.1x",
        ] {
            assert!(!valid_datetime(input), "{input:?}");
        }
    }
}
