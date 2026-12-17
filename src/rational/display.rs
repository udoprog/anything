use num::{BigInt, BigRational, Signed, ToPrimitive, Zero};
use std::fmt;
use std::fmt::Write;
use std::mem;

/// A display specification for a rational number.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct DisplaySpec {
    /// The number of digits to limit.
    pub limit: usize,
    /// The number of exponents to limit.
    pub exponent_limit: usize,
    /// Whether or not to show a `...` continuation.
    pub show_continuation: bool,
}

impl Default for DisplaySpec {
    fn default() -> Self {
        Self {
            limit: 6,
            exponent_limit: 8,
            show_continuation: true,
        }
    }
}

/// Perform formatting of a big rational.
pub struct Display<'a> {
    rational: &'a BigRational,
    spec: &'a DisplaySpec,
}

impl<'a> Display<'a> {
    pub(crate) fn new(rational: &'a BigRational, spec: &'a DisplaySpec) -> Self {
        Self { rational, spec }
    }

    /// Format a big number, as a single digit and up to `limit` more
    /// followed by its exponent.
    ///
    /// The continuation is only shown when a digit which is not zero is left
    /// out, and an exact number is shown without trailing zeros.
    fn format_big(
        &self,
        f: &mut fmt::Formatter<'_>,
        neg: bool,
        mut rem: BigInt,
        div: BigInt,
        den: &BigInt,
    ) -> fmt::Result {
        if neg {
            f.write_char('-')?;
        }

        let string = div.to_string();
        let mut digits = string.chars();

        if let Some(d) = digits.next() {
            f.write_char(d)?;
        }

        let mut mantissa = String::new();
        let mut shown = 0usize;
        let mut exp = 0usize;
        let mut exact = true;

        for d in digits {
            exp = exp.saturating_add(1);

            if shown < self.spec.limit {
                mantissa.push(d);
                shown = shown.saturating_add(1);
            } else if d != '0' {
                exact = false;
            }
        }

        for d in emit(&mut rem, den).take(self.spec.limit.saturating_sub(shown)) {
            if let Some(d) = char::from_digit(d.into(), 10) {
                mantissa.push(d);
            }
        }

        if !rem.is_zero() {
            exact = false;
        }

        if exact {
            mantissa.truncate(mantissa.trim_end_matches('0').len());
        }

        if !mantissa.is_empty() {
            f.write_char('.')?;
            f.write_str(&mantissa)?;
        }

        if !exact && self.spec.show_continuation {
            f.write_char('…')?;
        }

        if exp > 0 {
            f.write_char('e')?;
            fmt::Display::fmt(&exp, f)?;
        }

        Ok(())
    }

    fn format_whole(
        &self,
        f: &mut fmt::Formatter<'_>,
        neg: bool,
        mut rem: BigInt,
        div: &BigInt,
        den: &BigInt,
    ) -> fmt::Result {
        if neg {
            f.write_char('-')?;
        }

        fmt::Display::fmt(div, f)?;

        if rem.is_zero() {
            return Ok(());
        }

        if self.spec.limit > 0 {
            f.write_char('.')?;

            for d in emit(&mut rem, den).take(self.spec.limit) {
                fmt::Display::fmt(&d, f)?;
            }
        }

        if !rem.is_zero() && self.spec.show_continuation {
            f.write_char('…')?;
        }

        Ok(())
    }
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let neg = self.rational.is_negative();
        let mut rem = self.rational.numer().abs();
        let den = self.rational.denom().abs();

        let div = &rem / &den;
        rem -= &den * &div;

        if digits(div.clone()) >= self.spec.exponent_limit {
            return self.format_big(f, neg, rem, div, &den);
        }

        if !div.is_zero() || rem.is_zero() {
            return self.format_whole(f, neg, rem, &div, &den);
        }

        let mut exp = -1i32;
        let mut init = true;
        let mut dot = true;
        let mut takes_exp = true;
        let mut n = self.spec.limit;

        for d in emit(&mut rem, &den) {
            if n == 0 {
                break;
            }

            if d.is_zero() && takes_exp {
                exp = exp.saturating_sub(1);
                continue;
            }

            takes_exp = false;
            n = n.saturating_sub(1);

            if mem::take(&mut init) {
                if neg {
                    f.write_char('-')?;
                }

                if exp.unsigned_abs() as usize >= self.spec.exponent_limit {
                    d.fmt(f)?;
                    continue;
                }

                f.write_str("0.")?;

                for _ in exp..-1 {
                    f.write_char('0')?;
                }

                d.fmt(f)?;
                exp = 0;
                dot = false;
            } else {
                if mem::take(&mut dot) {
                    f.write_char('.')?;
                }

                d.fmt(f)?;
            }
        }

        if !rem.is_zero() && self.spec.show_continuation {
            f.write_char('…')?;
        }

        if exp != 0 {
            write!(f, "e{exp}")?;
        }

        Ok(())
    }
}

/// Internal helper to keep diving a value and emitting its digits.
///
/// Each emitted value is guaranteed to be smaller than 10.
fn emit<'a>(rem: &'a mut BigInt, den: &'a BigInt) -> impl Iterator<Item = u8> + 'a {
    std::iter::from_fn(move || {
        if rem.is_zero() {
            return None;
        }

        *rem *= 10u32;
        let div = &*rem / den;
        *rem -= den * &div;

        let div = div.to_u8()?;
        Some(div)
    })
}

/// Count the number of digits.
fn digits(mut rem: BigInt) -> usize {
    let mut count = 0usize;
    rem /= 10u32;

    while !rem.is_zero() {
        rem /= 10u32;
        count = count.saturating_add(1);
    }

    count
}
