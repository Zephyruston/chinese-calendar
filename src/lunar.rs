//! 农历转换核心算法

use crate::constants::*;

/// 获取指定公历年份的农历新年日期
/// 返回 (月份，日期)
pub fn get_chinese_new_year(western_year: u16) -> (u8, u8) {
    let idx = (western_year as usize).saturating_sub(MIN_YEAR as usize);
    if idx >= CHINESE_NEW_YEAR_DATE.len() {
        return (1, 1); // 默认值
    }
    let code = CHINESE_NEW_YEAR_DATE[idx];
    (code / 100, code % 100)
}

/// 判断是大月 (30 天) 还是小月 (29 天)
fn month_days_bos(big_or_small: bool) -> u8 {
    if big_or_small { 30 } else { 29 }
}

/// 从月份码中提取指定月份的天数
fn month_days_pusher(month_code: u16, push_i: u8) -> u8 {
    month_days_bos(((month_code >> push_i) & 0x1) == 1)
}

/// 解码月份码，获取当年每月天数列表及闰月月份
/// 返回 (每月天数列表，闰月月份，0 表示无闰月)
pub fn decode_month_code(month_code: u16, leap_days: u8) -> (Vec<u8>, u8) {
    let leap_month = (month_code >> 12) as u8;

    // 解析月份顺序：从 bit 11 (正月) 到 bit 0 (腊月)
    let all_months: Vec<u8> = (0..12)
        .map(|i| month_days_pusher(month_code, 11 - i))
        .collect();

    let days: Vec<u8> = if leap_month > 0 {
        // 有闰月，leap_month 表示闰几月
        let leap_idx = leap_month as usize; // 闰月在月份列表中的位置（0-based）
        let mut result = Vec::with_capacity(13);

        // 闰月之前的月份 (正月到闰月前一月)
        for &month_days in all_months.iter().take(leap_idx) {
            result.push(month_days);
        }
        // 闰月
        result.push(leap_days);
        // 闰月之后的月份 (闰月后一月到腊月)
        for &month_days in all_months.iter().take(12).skip(leap_idx) {
            result.push(month_days);
        }
        result
    } else {
        all_months
    };

    (days, leap_month)
}

/// 获取指定年份的月份码
pub fn get_month_code(western_year: u16) -> u16 {
    let idx = ((western_year as usize).saturating_sub(MIN_YEAR as usize)) * 2;
    if idx + 1 >= CHINESE_CALENDAR_MONTH_PER_YEAR.len() {
        return 0;
    }
    ((CHINESE_CALENDAR_MONTH_PER_YEAR[idx] as u16) << 8)
        | (CHINESE_CALENDAR_MONTH_PER_YEAR[idx + 1] as u16)
}

/// 获取指定年份的闰月天数
pub fn get_leap_size(western_year: u16) -> u8 {
    let idx = (western_year as usize).saturating_sub(MIN_YEAR as usize);
    if idx >= 201 {
        return 29; // 默认值
    }
    // 检查 LEAP_SIZE 中对应位是 0 还是 1
    let byte_idx = idx / 8;
    let bit_idx = idx % 8;
    let is_big = (LEAP_SIZE[byte_idx] >> bit_idx) & 1 == 1;
    if is_big { 30 } else { 29 }
}

/// 获取指定年份的农历月份信息
/// 返回 (每月天数列表，闰月月份)
pub fn get_chinese_calendar_month_list(western_year: u16) -> (Vec<u8>, u8) {
    let month_code = get_month_code(western_year);
    let leap_days = get_leap_size(western_year);
    decode_month_code(month_code, leap_days)
}

/// 农历日期结构体
#[derive(Debug, Clone)]
pub struct LunarDate {
    /// 农历年 (农历新年所在的公历年份)
    pub year: u16,
    /// 农历月
    pub month: u8,
    /// 是否闰月
    pub is_leap: bool,
    /// 农历日
    pub day: u8,
    /// 小时
    pub hour: u8,
    /// 分钟
    pub minute: u8,
    /// 秒
    pub second: u8,
}

/// 计算两个日期之间的天数 (从 date1 到 date2)
fn days_between(year1: u16, month1: u8, day1: u8, year2: u16, month2: u8, day2: u8) -> Option<i32> {
    // 使用 chrono 计算天数
    use chrono::NaiveDate;

    let d1 = NaiveDate::from_ymd_opt(year1 as i32, month1 as u32, day1 as u32)?;
    let d2 = NaiveDate::from_ymd_opt(year2 as i32, month2 as u32, day2 as u32)?;

    Some((d2 - d1).num_days() as i32)
}

impl LunarDate {
    /// 从公历日期创建农历日期
    pub fn from_western_date(year: u16, month: u8, day: u8) -> Option<Self> {
        Self::from_western_datetime(year, month, day, 0, 0, 0)
    }

    /// 从公历日期时间创建农历日期
    pub fn from_western_datetime(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Option<Self> {
        // 先确定农历年
        let (new_year_month, new_year_day) = get_chinese_new_year(year);

        // 如果还没到农历新年，农历年份是去年
        let lunar_year =
            if month < new_year_month || (month == new_year_month && day < new_year_day) {
                year - 1
            } else {
                year
            };

        // 计算距离农历新年的天数
        let (ny_month, ny_day) = get_chinese_new_year(lunar_year);
        let days = days_between(lunar_year, ny_month, ny_day, year, month, day)?;

        if days < 0 {
            return None;
        }

        // 获取该年的月份信息
        let (month_days, leap_month) = get_chinese_calendar_month_list(lunar_year);

        // 计算是第几个月
        let mut passed_days = 0i32;
        let mut lunar_month = 1u8;
        let mut is_leap = false;

        for (i, &days_in_month) in month_days.iter().enumerate() {
            if passed_days + days_in_month as i32 > days {
                lunar_month = (i + 1) as u8;
                // 判断是否在闰月
                if leap_month > 0 && i == leap_month as usize {
                    is_leap = true;
                }
                break;
            }
            passed_days += days_in_month as i32;
        }

        // 计算该月的第几天
        let lunar_day = days - passed_days + 1;

        Some(LunarDate {
            year: lunar_year,
            month: lunar_month,
            is_leap,
            day: lunar_day as u8,
            hour,
            minute,
            second,
        })
    }

    /// 获取干支年 (如 "甲辰")
    pub fn gan_zhi_year(&self) -> String {
        let offset = (self.year as i32 - 1984).rem_euclid(60);
        let stem_idx = offset % 10;
        let branch_idx = offset % 12;
        format!(
            "{}{}",
            CELESTIAL_STEMS.chars().nth(stem_idx as usize).unwrap(),
            TERRESTRIAL_BRANCHES
                .chars()
                .nth(branch_idx as usize)
                .unwrap()
        )
    }

    /// 获取生肖 (如 "龙")
    pub fn zodiac(&self) -> char {
        let offset = (self.year as i32 - 1984).rem_euclid(12);
        CHINESE_ZODIACS.chars().nth(offset as usize).unwrap()
    }

    /// 获取汉字月份 (如 "正", "二", "冬")
    pub fn month_in_hanzi(&self) -> char {
        MONTHS_IN_HANZI.chars().nth(self.month as usize).unwrap()
    }

    /// 获取数序纪日 (如 "初十", "廿六")
    pub fn numeric_day_in_hanzi(&self) -> String {
        let day = self.day;
        // 初一～初九
        if (1..=9).contains(&day) {
            return format!("初{}", NUM_IN_HANZI.chars().nth(day as usize).unwrap());
        }
        // 初十
        if day == 10 {
            return "初十".to_string();
        }
        // 十一～十九
        if (11..=19).contains(&day) {
            let ones = day % 10;
            return format!("十{}", NUM_IN_HANZI.chars().nth(ones as usize).unwrap());
        }
        // 二十～廿九
        if (20..=29).contains(&day) {
            let ones = day % 10;
            return format!("廿{}", NUM_IN_HANZI.chars().nth(ones as usize).unwrap());
        }
        // 三十
        if day == 30 {
            return "三十".to_string();
        }
        // 默认
        "初一".to_string()
    }

    /// 格式化输出中文日期
    pub fn format(&self) -> String {
        let leap_str = if self.is_leap { "闰" } else { "" };
        format!(
            "{}{}月{}日 干支{} {}年",
            leap_str,
            self.month_in_hanzi(),
            self.numeric_day_in_hanzi(),
            self.gan_zhi_year(),
            self.zodiac()
        )
    }

    /// 格式化输出中文日期 (详细版，包含时分秒)
    pub fn format_verbose(&self) -> String {
        let leap_str = if self.is_leap { "闰" } else { "" };
        format!(
            "{}{}月{}日 干支{} {}年 {:02}:{:02}:{:02}",
            leap_str,
            self.month_in_hanzi(),
            self.numeric_day_in_hanzi(),
            self.gan_zhi_year(),
            self.zodiac(),
            self.hour,
            self.minute,
            self.second
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lunar_new_year() {
        let (month, day) = get_chinese_new_year(2026);
        println!("2026 年农历新年：{}月{}日", month, day);
    }

    #[test]
    fn test_lunar_date() {
        let lunar = LunarDate::from_western_date(2026, 2, 19).unwrap();
        println!("{}", lunar.format());
    }
}
