use crate::ast::Currency as AstCurrency;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum Currency {
    USD,
    EUR,
    GBP,
    JPY,
}
impl From<AstCurrency> for Currency {
    fn from(c: AstCurrency) -> Self {
        match c {
            AstCurrency::USD => Self::USD,
            AstCurrency::EUR => Self::EUR,
        }
    }
}
impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::USD => "USD",
                Self::EUR => "EUR",
                Self::GBP => "GBP",
                Self::JPY => "JPY",
            }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money {
    pub minor: i128,
    pub currency: Currency,
    pub scale: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Reject,
    HalfEven,
    HalfUp,
    Floor,
    Ceiling,
}
impl Money {
    pub fn new(minor: i128, currency: Currency, scale: u8) -> Result<Self, String> {
        if scale > 18 {
            return Err("Money scale must be between 0 and 18".into());
        }
        Ok(Self {
            minor,
            currency,
            scale,
        })
    }
    pub fn parse(input: &str, currency: Currency, scale: u8) -> Result<Self, String> {
        if input.trim() != input || input.is_empty() {
            return Err("amount must be a non-empty canonical decimal".into());
        }
        let neg = input.starts_with('-');
        let raw = if neg { &input[1..] } else { input };
        let mut p = raw.split('.');
        let whole = p.next().unwrap();
        let frac = p.next().unwrap_or("");
        if p.next().is_some()
            || whole.is_empty()
            || !whole.chars().all(|c| c.is_ascii_digit())
            || !frac.chars().all(|c| c.is_ascii_digit())
            || frac.len() > scale as usize
        {
            return Err(format!("invalid decimal '{}' for scale {}", input, scale));
        }
        let mut digits = frac.to_string();
        while digits.len() < scale as usize {
            digits.push('0');
        }
        let base = 10i128.checked_pow(scale as u32).ok_or("scale overflow")?;
        let n = whole
            .parse::<i128>()
            .map_err(|_| "amount overflow")?
            .checked_mul(base)
            .and_then(|v| {
                v.checked_add(if digits.is_empty() {
                    0
                } else {
                    digits.parse().ok()?
                })
            })
            .ok_or("amount overflow")?;
        Self::new(if neg { -n } else { n }, currency, scale)
    }
    pub fn checked_add(self, other: Self) -> Result<Self, String> {
        self.same_currency(other)?;
        if self.scale != other.scale {
            return Err("money scales differ; normalize explicitly".into());
        };
        Self::new(
            self.minor
                .checked_add(other.minor)
                .ok_or("money overflow")?,
            self.currency,
            self.scale,
        )
    }
    pub fn checked_sub(self, other: Self) -> Result<Self, String> {
        self.same_currency(other)?;
        if self.scale != other.scale {
            return Err("money scales differ; normalize explicitly".into());
        };
        Self::new(
            self.minor
                .checked_sub(other.minor)
                .ok_or("money overflow")?,
            self.currency,
            self.scale,
        )
    }
    pub fn same_currency(self, other: Self) -> Result<(), String> {
        if self.currency != other.currency {
            Err(format!(
                "currency mismatch: {} and {}; explicit conversion required",
                self.currency, other.currency
            ))
        } else {
            Ok(())
        }
    }
    pub fn convert(
        self,
        to: Currency,
        rate: ExchangeRate,
        rounding: Rounding,
    ) -> Result<Self, String> {
        if rate.from != self.currency || rate.to != to {
            return Err("exchange rate currencies do not match money".into());
        }
        let numerator = self
            .minor
            .checked_mul(rate.numerator)
            .ok_or("conversion overflow")?;
        let q = numerator / rate.denominator;
        let r = numerator % rate.denominator;
        let adj = if r == 0 {
            0
        } else {
            match rounding {
                Rounding::Reject => return Err("conversion requires rounding".into()),
                Rounding::Floor => {
                    if numerator < 0 {
                        -1
                    } else {
                        0
                    }
                }
                Rounding::Ceiling => {
                    if numerator > 0 {
                        1
                    } else {
                        0
                    }
                }
                Rounding::HalfUp => {
                    let twice = r
                        .checked_abs()
                        .and_then(|v| v.checked_mul(2))
                        .ok_or("rounding overflow")?;
                    if twice >= rate.denominator {
                        if numerator < 0 {
                            -1
                        } else {
                            1
                        }
                    } else {
                        0
                    }
                }
                Rounding::HalfEven => {
                    let twice = r
                        .checked_abs()
                        .and_then(|v| v.checked_mul(2))
                        .ok_or("rounding overflow")?;
                    if twice > rate.denominator || (twice == rate.denominator && q % 2 != 0) {
                        if numerator < 0 {
                            -1
                        } else {
                            1
                        }
                    } else {
                        0
                    }
                }
            }
        };
        Self::new(
            q.checked_add(adj).ok_or("conversion overflow")?,
            to,
            self.scale,
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExchangeRate {
    pub from: Currency,
    pub to: Currency,
    pub numerator: i128,
    pub denominator: i128,
}
impl ExchangeRate {
    pub fn new(
        from: Currency,
        to: Currency,
        numerator: i128,
        denominator: i128,
    ) -> Result<Self, String> {
        if denominator <= 0 || numerator < 0 {
            return Err("exchange rate must be non-negative with a positive denominator".into());
        }
        Ok(Self {
            from,
            to,
            numerator,
            denominator,
        })
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage {
    pub basis_points: i32,
}
impl Percentage {
    pub fn from_basis_points(v: i32) -> Result<Self, String> {
        if !(-1_000_000..=1_000_000).contains(&v) {
            Err("percentage out of bounds".into())
        } else {
            Ok(Self { basis_points: v })
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AccountId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TransactionId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Category(pub String);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}
impl Date {
    pub fn parse(s: &str) -> Result<Self, String> {
        let v: Vec<_> = s.split('-').collect();
        if v.len() != 3 {
            return Err("date must be YYYY-MM-DD".into());
        };
        if v[0].len() != 4 || v[1].len() != 2 || v[2].len() != 2 {
            return Err("date must use zero-padded YYYY-MM-DD".into());
        }
        let d = Self {
            year: v[0].parse().map_err(|_| "invalid year")?,
            month: v[1].parse().map_err(|_| "invalid month")?,
            day: v[2].parse().map_err(|_| "invalid day")?,
        };
        let leap =
            d.year.is_multiple_of(4) && (!d.year.is_multiple_of(100) || d.year.is_multiple_of(400));
        let days = match d.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        if days == 0 || d.day == 0 || d.day > days {
            return Err("invalid date".into());
        };
        Ok(d)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateTime {
    pub date: Date,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub timezone: String,
}
impl DateTime {
    pub fn parse(s: &str) -> Result<Self, String> {
        let (date, time) = s
            .split_once('T')
            .ok_or("datetime must use YYYY-MM-DDTHH:MM:SS±HH:MM")?;
        let tz_pos = time[1..]
            .find(['+', '-'])
            .map(|x| x + 1)
            .ok_or("datetime timezone is required")?;
        let (clock, tz) = time.split_at(tz_pos);
        if tz.len() != 6 || !matches!(&tz[0..1], "+" | "-") || &tz[3..4] != ":" {
            return Err("timezone must use ±HH:MM".into());
        }
        let tz_hour: u8 = tz[1..3].parse().map_err(|_| "invalid timezone hour")?;
        let tz_minute: u8 = tz[4..6].parse().map_err(|_| "invalid timezone minute")?;
        if tz_hour > 23 || tz_minute > 59 {
            return Err("invalid timezone offset".into());
        }
        let p: Vec<_> = clock.split(':').collect();
        if p.len() != 3 {
            return Err("invalid time".into());
        };
        let d = Date::parse(date)?;
        let x = Self {
            date: d,
            hour: p[0].parse().map_err(|_| "invalid hour")?,
            minute: p[1].parse().map_err(|_| "invalid minute")?,
            second: p[2].parse().map_err(|_| "invalid second")?,
            timezone: tz.to_string(),
        };
        if x.hour > 23 || x.minute > 59 || x.second > 59 {
            return Err("invalid time".into());
        };
        Ok(x)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_money() {
        let a = Money::parse("10.25", Currency::USD, 2).unwrap();
        assert_eq!(a.minor, 1025);
        assert!(a
            .same_currency(Money::parse("1.00", Currency::EUR, 2).unwrap())
            .is_err());
    }
    #[test]
    fn rejects_ambiguous_datetime() {
        assert!(DateTime::parse("2027-01-01T12:00:00").is_err());
    }
}
