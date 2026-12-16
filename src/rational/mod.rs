//! Helper module for calculating rational numbers.

use because::Context as _;
use num::integer::Integer;
use num::traits::Pow;
use num::{BigInt, BigRational, One, Signed, ToPrimitive, Zero};
use serde::{de, ser};
use std::str::FromStr;
use std::{fmt, ops};

mod display;
pub use self::display::{Display, DisplaySpec};

#[cfg(test)]
mod tests;

/// The most bits the numerator or denominator of a calculated value may have,
/// which makes `10^10000` the largest power of ten.
pub(crate) const MAX_BITS: u64 = 33_220;

/// Why [Rational::bounded_pow] failed.
pub(crate) enum PowError {
    DivideByZero,
    TooLarge,
}

/// A rational number.
#[derive(Clone, PartialEq, Eq)]
pub struct Rational {
    rational: BigRational,
}

impl Rational {
    /// Construct a new rational number. Returns `None` if `denom` is zero.
    pub fn new<N, D>(numer: N, denom: D) -> Option<Self>
    where
        N: Into<BigInt>,
        D: Into<BigInt>,
    {
        let denom = denom.into();

        if denom.is_zero() {
            return None;
        }

        Some(Self {
            rational: BigRational::new(numer.into(), denom),
        })
    }

    /// Construct a whole number.
    pub fn integer<N>(value: N) -> Self
    where
        N: Into<BigInt>,
    {
        Self {
            rational: BigRational::from_integer(value.into()),
        }
    }

    /// Test if this is an integer.
    pub fn is_integer(&self) -> bool {
        self.rational.is_integer()
    }

    /// Gets an immutable reference to the numerator.
    pub fn numer(&self) -> &BigInt {
        self.rational.numer()
    }

    /// Gets an immutable reference to the denominator.
    pub fn denom(&self) -> &BigInt {
        self.rational.denom()
    }

    /// Construct from a 64-bit float. Returns `None` if the float is not a number.
    pub fn from_f64(value: f64) -> Option<Self> {
        let rational = BigRational::from_float(value)?;
        Some(Self { rational })
    }

    /// Returns the reciprocal, or `None` if this is zero.
    pub fn checked_recip(&self) -> Option<Self> {
        if self.rational.is_zero() {
            return None;
        }

        Some(Self {
            rational: self.rational.recip(),
        })
    }

    /// Divide by `rhs`, or `None` if `rhs` is zero.
    pub fn checked_div(&self, rhs: &Self) -> Option<Self> {
        if rhs.rational.is_zero() {
            return None;
        }

        Some(Self {
            rational: &self.rational / &rhs.rational,
        })
    }

    /// Format this rational number.
    pub fn display<'a>(&'a self, spec: &'a DisplaySpec) -> Display<'a> {
        Display::new(&self.rational, spec)
    }

    /// Raise to the power of `expon`, or `None` if this is zero and `expon` is
    /// negative.
    pub fn checked_pow(&self, expon: i32) -> Option<Self> {
        if expon < 0 && self.rational.is_zero() {
            return None;
        }

        Some(Self {
            rational: Pow::pow(&self.rational, expon),
        })
    }

    /// Whether the numerator or denominator has more than [MAX_BITS] bits.
    pub(crate) fn is_too_large(&self) -> bool {
        self.rational.numer().bits() > MAX_BITS || self.rational.denom().bits() > MAX_BITS
    }

    /// Raise to the power of `expon`, refusing a result which
    /// [is too large](Self::is_too_large) before spending time on it.
    pub(crate) fn bounded_pow(&self, expon: &BigInt) -> Result<Self, PowError> {
        if expon.is_zero() {
            return Ok(Self::integer(1));
        }

        if self.rational.is_zero() {
            if expon.is_negative() {
                return Err(PowError::DivideByZero);
            }

            return Ok(self.clone());
        }

        let bits = self.numer().bits().max(self.denom().bits());

        // Only 1 and -1 have a single bit in both parts.
        if bits <= 1 {
            let negative = self.rational.is_negative() && expon.is_odd();
            return Ok(Self::integer(if negative { -1 } else { 1 }));
        }

        // Each factor adds at least `bits - 1` bits.
        let n = expon.magnitude().to_u64().ok_or(PowError::TooLarge)?;

        if n.checked_mul(bits.saturating_sub(1))
            .is_none_or(|bits| bits > MAX_BITS)
        {
            return Err(PowError::TooLarge);
        }

        let n = i32::try_from(n).map_err(|_| PowError::TooLarge)?;
        let n = if expon.is_negative() {
            n.saturating_neg()
        } else {
            n
        };

        let out = Self {
            rational: Pow::pow(&self.rational, n),
        };

        if out.is_too_large() {
            return Err(PowError::TooLarge);
        }

        Ok(out)
    }

    /// Round the current rational to it's closest whole number.
    pub fn round(&self) -> Rational {
        Self {
            rational: self.rational.round(),
        }
    }

    /// Round this rational to its floor.
    pub fn floor(&self) -> Rational {
        Self {
            rational: self.rational.floor(),
        }
    }

    /// Round this rational to its ceiling.
    pub fn ceil(&self) -> Rational {
        Self {
            rational: self.rational.ceil(),
        }
    }
}

impl ops::Add<Rational> for Rational {
    type Output = Rational;

    fn add(self, rhs: Rational) -> Self::Output {
        Self {
            rational: self.rational + rhs.rational,
        }
    }
}

impl ops::Sub<Rational> for Rational {
    type Output = Rational;

    fn sub(self, rhs: Rational) -> Self::Output {
        Self {
            rational: self.rational - rhs.rational,
        }
    }
}

impl ops::Mul<Rational> for Rational {
    type Output = Rational;

    fn mul(self, rhs: Rational) -> Self::Output {
        Self {
            rational: self.rational * rhs.rational,
        }
    }
}

impl ops::Mul<&Rational> for Rational {
    type Output = Rational;

    fn mul(self, rhs: &Rational) -> Self::Output {
        Self {
            rational: self.rational * &rhs.rational,
        }
    }
}

impl ops::Mul<&Rational> for &Rational {
    type Output = Rational;

    fn mul(self, rhs: &Rational) -> Self::Output {
        Rational {
            rational: &self.rational * &rhs.rational,
        }
    }
}

impl ops::AddAssign<Rational> for Rational {
    fn add_assign(&mut self, rhs: Rational) {
        self.rational += rhs.rational;
    }
}

impl ops::AddAssign<&Rational> for Rational {
    fn add_assign(&mut self, rhs: &Rational) {
        self.rational += &rhs.rational;
    }
}

impl ops::SubAssign<Rational> for Rational {
    fn sub_assign(&mut self, rhs: Rational) {
        self.rational -= rhs.rational;
    }
}

impl ops::SubAssign<&Rational> for Rational {
    fn sub_assign(&mut self, rhs: &Rational) {
        self.rational -= &rhs.rational;
    }
}

impl ops::MulAssign<Rational> for Rational {
    fn mul_assign(&mut self, rhs: Rational) {
        self.rational *= rhs.rational;
    }
}

impl ops::MulAssign<&Rational> for Rational {
    fn mul_assign(&mut self, rhs: &Rational) {
        self.rational *= &rhs.rational;
    }
}

impl One for Rational {
    fn one() -> Self {
        Self {
            rational: One::one(),
        }
    }

    fn is_one(&self) -> bool
    where
        Self: PartialEq,
    {
        self.rational.is_one()
    }
}

impl Zero for Rational {
    fn zero() -> Self {
        Self {
            rational: Zero::zero(),
        }
    }

    fn is_zero(&self) -> bool {
        self.rational.is_zero()
    }
}

impl ToPrimitive for Rational {
    fn to_i8(&self) -> Option<i8> {
        self.rational.to_i8()
    }

    fn to_i16(&self) -> Option<i16> {
        self.rational.to_i16()
    }

    fn to_i128(&self) -> Option<i128> {
        self.rational.to_i128()
    }

    fn to_usize(&self) -> Option<usize> {
        self.rational.to_usize()
    }

    fn to_u8(&self) -> Option<u8> {
        self.rational.to_u8()
    }

    fn to_isize(&self) -> Option<isize> {
        self.rational.to_isize()
    }

    fn to_u16(&self) -> Option<u16> {
        self.rational.to_u16()
    }

    fn to_u32(&self) -> Option<u32> {
        self.rational.to_u32()
    }

    fn to_u64(&self) -> Option<u64> {
        self.rational.to_u64()
    }

    fn to_u128(&self) -> Option<u128> {
        self.rational.to_u128()
    }

    fn to_f32(&self) -> Option<f32> {
        self.rational.to_f32()
    }

    fn to_f64(&self) -> Option<f64> {
        self.rational.to_f64()
    }

    fn to_i32(&self) -> Option<i32> {
        self.rational.to_i32()
    }

    fn to_i64(&self) -> Option<i64> {
        self.rational.to_i64()
    }
}

/// Failed to parse a rational number.
#[derive(because::Error)]
pub struct ParseRationalError {
    message: Message,
}

impl ParseRationalError {
    /// Whether the number is well formed but larger than a calculation takes.
    pub(crate) fn is_too_large(&self) -> bool {
        matches!(self.message, Message::TooLarge)
    }
}

#[derive(because::Message)]
enum Message {
    #[message("illegal numeric value")]
    Illegal,
    #[message("number is too large")]
    TooLarge,
}

impl FromStr for Rational {
    type Err = ParseRationalError;

    fn from_str(number: &str) -> Result<Self, Self::Err> {
        let mut dot = false;
        let mut init = false;
        // Digits after the dot.
        let mut dots = 0i64;
        // Zeros read but not yet multiplied into `mantissa`, so that trailing
        // zeros only move the exponent.
        let mut zeros = 0i64;
        let mut exp = 0i64;

        let mut mantissa = BigInt::zero();
        let ten = Rational::integer(10);

        let mut it = number.bytes().peekable();

        let neg = if let Some(b'-' | b'+') = it.peek() {
            matches!(it.next(), Some(b'-'))
        } else {
            false
        };

        while let Some(b) = it.next() {
            match b {
                // Ignore leading zeros.
                b'0' if !init => {
                    continue;
                }
                b'0'..=b'9' => {
                    init = true;

                    if dot {
                        dots = dots.checked_add(1).context(Message::TooLarge)?;
                    }

                    if b == b'0' {
                        zeros = zeros.checked_add(1).context(Message::TooLarge)?;
                        continue;
                    }

                    if !mantissa.is_zero() {
                        let shift = zeros.checked_add(1).context(Message::TooLarge)?;
                        let shift = ten
                            .bounded_pow(&BigInt::from(shift))
                            .map_err(|_| Message::TooLarge)?;
                        mantissa *= shift.numer();
                    }

                    zeros = 0;
                    mantissa += BigInt::from(b.saturating_sub(b'0'));

                    if mantissa.bits() > MAX_BITS {
                        return Err(Message::TooLarge.into());
                    }
                }
                b'.' if !dot => {
                    init = true;
                    dot = true;
                }
                b'e' | b'E' => {
                    let neg = if let Some(b'-' | b'+') = it.peek() {
                        matches!(it.next(), Some(b'-'))
                    } else {
                        false
                    };

                    for b in it {
                        let n = match b {
                            b'0'..=b'9' => i64::from(b.saturating_sub(b'0')),
                            _ => return Err(Message::Illegal.into()),
                        };

                        exp = exp
                            .checked_mul(10)
                            .and_then(|exp| exp.checked_add(n))
                            .context(Message::TooLarge)?;
                    }

                    if neg {
                        exp = exp.saturating_neg();
                    }

                    break;
                }
                _ => {
                    return Err(Message::Illegal.into());
                }
            }
        }

        if mantissa.is_zero() {
            return Ok(Rational::integer(0));
        }

        let exp = zeros
            .checked_sub(dots)
            .and_then(|n| n.checked_add(exp))
            .context(Message::TooLarge)?;

        let scale = ten
            .bounded_pow(&BigInt::from(exp))
            .map_err(|_| Message::TooLarge)?;

        let mantissa = if neg { -mantissa } else { mantissa };

        let out = Rational {
            rational: BigRational::from_integer(mantissa) * scale.rational,
        };

        if out.is_too_large() {
            return Err(Message::TooLarge.into());
        }

        Ok(out)
    }
}

impl<'de> de::Deserialize<'de> for Rational {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        let rational = BigRational::deserialize(deserializer)?;

        Ok(Self { rational })
    }
}

impl ser::Serialize for Rational {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.rational.serialize(serializer)
    }
}

impl fmt::Debug for Rational {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let spec = Default::default();
        write!(f, "{}", self.display(&spec))
    }
}
