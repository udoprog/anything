use crate::error::Message;
use crate::powers::Powers;
use crate::rational::{PowError, Rational};
use crate::syntax::parser::{Parser, Syntax};
use crate::unit::{Conversion, ConversionFraction, Unit};
use crate::Error;
use because::Context as _;
use serde::{Deserialize, Serialize};
use std::collections::{btree_map, BTreeMap};
use std::fmt;
use std::iter::FromIterator;

/// Why units could not be combined or converted.
pub(crate) enum CompoundError {
    Conversion,
    DivideByZero,
    PowerOverflow,
    TooLarge,
}

impl CompoundError {
    pub(crate) fn into_message(self, from: Compound, to: Compound) -> Message {
        match self {
            CompoundError::Conversion => Message::ConversionNotPossible { from, to },
            CompoundError::DivideByZero => Message::DivideByZero,
            CompoundError::PowerOverflow => Message::PowerOverflow,
            CompoundError::TooLarge => Message::TooLarge,
        }
    }
}

/// Why [Compound::update] rejected a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UpdateError {
    /// The unit is already present with another prefix.
    PrefixMismatch {
        /// The prefix which is present.
        expected: i32,
    },
    /// The power of the unit does not fit in an [i32].
    PowerOverflow,
}

/// The data for a base.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct State {
    /// The current power.
    pub power: i32,
    /// The current prefix.
    pub prefix: i32,
}

impl From<(i32, i32)> for State {
    fn from((power, prefix): (i32, i32)) -> Self {
        Self { power, prefix }
    }
}

/// A complex unit which supports powers and prefixes.
///
/// It uses a sparse internal representation where each unit is mapped to a
/// 32-bit signed power (which can be negative to indicate reciprocals) and
/// their corresponding SI prefix as the power of 10 it corresponds to.
///
/// ```
/// use anything::{Compound, Unit};
/// use std::iter::FromIterator;
///
/// let b = Compound::from_iter([(Unit::Meter, (1, -2)), (Unit::Second, (-2, 0))]);
/// assert_eq!(b.to_string(), "cm/s²");
/// ```
#[derive(Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compound {
    names: BTreeMap<Unit, State>,
}

impl Compound {
    /// Construct the empty unit.
    ///
    /// ```
    /// let unit = anything::Compound::empty();
    /// assert!(unit.is_empty());
    /// ```
    pub fn empty() -> Self {
        Self {
            names: BTreeMap::new(),
        }
    }

    /// Internal only function to construct a new unit, dropping any names with
    /// a power of 0.
    pub(crate) fn new(names: BTreeMap<Unit, State>) -> Self {
        let mut names = names;
        names.retain(|_, s| s.power != 0);
        Self { names }
    }

    /// Insert powers of the given unit, ensures that the prefix of any existing
    /// units matches and that the resulting power is in range.
    pub fn update(&mut self, unit: Unit, power: i32, prefix: i32) -> Result<(), UpdateError> {
        match self.names.entry(unit) {
            btree_map::Entry::Vacant(e) => {
                if power != 0 {
                    e.insert(State { power, prefix });
                }

                Ok(())
            }
            btree_map::Entry::Occupied(mut e) => {
                let state = e.get_mut();

                if state.prefix != prefix {
                    return Err(UpdateError::PrefixMismatch {
                        expected: state.prefix,
                    });
                }

                state.power = state
                    .power
                    .checked_add(power)
                    .ok_or(UpdateError::PowerOverflow)?;

                if state.power == 0 {
                    e.remove_entry();
                    return Ok(());
                }

                Ok(())
            }
        }
    }

    /// Update the power of the given unit, dropping it if the power is 0.
    pub fn update_power(&mut self, unit: Unit, power: i32) {
        if let btree_map::Entry::Occupied(mut e) = self.names.entry(unit) {
            if power == 0 {
                e.remove();
            } else {
                e.get_mut().power = power;
            }
        }
    }

    /// Test if this unit has a numerator.
    pub fn has_numerator(&self) -> bool {
        self.names.values().any(|s| s.power > 0)
    }

    /// Test if the unit is the special empty unit.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Test if this unit is an acceleration unit.
    pub fn is_acceleration(&self) -> bool {
        let Some((_, bases)) = self.base_units() else {
            return false;
        };

        if bases.len() != 2 {
            return false;
        }

        let meter = bases.get(Unit::Meter);
        let second = bases.get(Unit::Second);
        meter == Some(1) && second == Some(-2)
    }

    /// Calculate the factor for coercing one unit to another.
    pub(crate) fn factor(&self, other: &Self, value: &mut Rational) -> Result<bool, CompoundError> {
        if self.is_empty() || other.is_empty() {
            return Ok(true);
        }

        let (_, lhs_bases) = self.base_units().ok_or(CompoundError::PowerOverflow)?;
        let (_, rhs_bases) = other.base_units().ok_or(CompoundError::PowerOverflow)?;

        if lhs_bases.len() != rhs_bases.len() {
            return Ok(false);
        }

        for (name, rhs) in &rhs_bases {
            let lhs = match lhs_bases.get(name) {
                Some(lhs) => lhs,
                None => return Ok(false),
            };

            if lhs != rhs {
                return Ok(false);
            }
        }

        let absolute = other.is_absolute();

        for (name, state) in &other.names {
            *value *= prefix_factor(state.prefix, state.power)?;

            if let Some(conversion) = name.conversion() {
                apply_conversion(state.power, value, conversion, absolute)?;
            }
        }

        let absolute = self.is_absolute();

        for (name, state) in &self.names {
            if let Some(conversion) = name.conversion() {
                apply_conversion(negate(state.power)?, value, conversion, absolute)?;
            }

            *value *= prefix_factor(state.prefix, negate(state.power)?)?;
        }

        Ok(true)
    }

    /// Raise the unit to the power of `n`, keeping its prefixes.
    pub(crate) fn pow(&self, n: i32) -> Result<Self, CompoundError> {
        let mut names = BTreeMap::new();

        for (unit, state) in &self.names {
            let power = multiply(state.power, n)?;
            let prefix = state.prefix;
            names.insert(*unit, State { power, prefix });
        }

        Ok(Compound::new(names))
    }

    /// Whether this is a single unit at power 1. An offset unit like `°C` is
    /// then a point on its scale, and anywhere else a difference on it.
    fn is_absolute(&self) -> bool {
        let mut it = self.names.values();
        matches!((it.next(), it.next()), (Some(state), None) if state.power == 1)
    }

    /// Calculate multiplication factors for the given multiplication.
    pub(crate) fn mul(
        &self,
        other: &Self,
        n: i32,
        lhs: &mut Rational,
        rhs: &mut Rational,
    ) -> Result<Self, CompoundError> {
        if self.is_empty() {
            return other.pow(n);
        }

        if other.is_empty() {
            return Ok(self.clone());
        }

        let (lhs_der, lhs_bases) = self.base_units().ok_or(CompoundError::PowerOverflow)?;
        let (rhs_der, rhs_bases) = other.base_units().ok_or(CompoundError::PowerOverflow)?;

        let mut names = BTreeMap::new();

        for (name, power) in lhs_bases {
            names.insert(name, State { power, prefix: 0 });
        }

        for (name, power) in rhs_bases {
            match names.entry(name) {
                btree_map::Entry::Vacant(e) => {
                    e.insert(State {
                        power: multiply(power, n)?,
                        prefix: 0,
                    });
                }
                btree_map::Entry::Occupied(mut e) => {
                    e.get_mut().power = add(e.get().power, multiply(power, n)?)?;

                    if e.get().power == 0 {
                        e.remove_entry();
                    }
                }
            }
        }

        for (name, state) in &self.names {
            *lhs *= prefix_factor(state.prefix, state.power)?;

            if let Some(conversion) = name.conversion() {
                apply_conversion(state.power, lhs, conversion, false)?;
            }
        }

        for (name, state) in &other.names {
            *rhs *= prefix_factor(state.prefix, state.power)?;

            if let Some(conversion) = name.conversion() {
                apply_conversion(state.power, rhs, conversion, false)?;
            }
        }

        // NB: reconstruct units if possible.
        reconstruct(lhs_der, 1, lhs, &mut names)?;
        reconstruct(rhs_der, n, rhs, &mut names)?;

        return Ok(Compound::new(names));

        /// Reconstruct names.
        fn reconstruct(
            der: Vec<(Unit, i32)>,
            n: i32,
            out: &mut Rational,
            names: &mut BTreeMap<Unit, State>,
        ) -> Result<(), CompoundError> {
            let mut powers = Powers::default();

            // Step where we try to reconstruct some of the deconstructed names.
            // We use the left-hand side to guide us on possible alternatives.
            for (unit, power) in der {
                powers.clear();

                if !unit
                    .powers(&mut powers, 1)
                    .ok_or(CompoundError::PowerOverflow)?
                {
                    continue;
                }

                let mod_power = match bases_match(multiply(power, n)?, &powers, names) {
                    Some(power) => power,
                    None => continue,
                };

                for (u, s) in &powers {
                    if let btree_map::Entry::Occupied(mut e) = names.entry(u) {
                        e.get_mut().power = subtract(e.get().power, multiply(s, mod_power)?)?;

                        if e.get().power == 0 {
                            e.remove_entry();
                        }
                    }
                }

                match names.entry(unit) {
                    btree_map::Entry::Vacant(e) => {
                        e.insert(State {
                            power: mod_power,
                            prefix: 0,
                        });
                    }
                    btree_map::Entry::Occupied(mut e) => {
                        e.get_mut().power = add(e.get().power, mod_power)?;
                    }
                };

                if let Some(conversion) = unit.conversion() {
                    // `out` is the side which contributed the unit, so that a
                    // conversion is undone on the value it was applied to. `n`
                    // turns mod_power back into the power on that side, which
                    // is negated to undo the conversion.
                    let power = negate(multiply(mod_power, n)?)?;
                    apply_conversion(power, out, conversion, false)?;
                }
            }

            Ok(())
        }

        fn bases_match(
            mut power: i32,
            powers: &Powers,
            names: &BTreeMap<Unit, State>,
        ) -> Option<i32> {
            for (unit, base) in powers {
                power = largest_fit(unit, base, power, names)?;
            }

            Some(power)
        }

        /// The largest power of the sign of `power` and no larger in
        /// magnitude, which times `base` has the sign of the power of `unit`
        /// in `names` and a magnitude no larger than it.
        fn largest_fit(
            unit: Unit,
            base: i32,
            power: i32,
            names: &BTreeMap<Unit, State>,
        ) -> Option<i32> {
            let s = names.get(&unit)?.power;

            if base == 0 || power == 0 || base.signum().checked_mul(power.signum())? != s.signum() {
                return None;
            }

            let fit = s.unsigned_abs().checked_div(base.unsigned_abs())?;
            let fit = fit.min(power.unsigned_abs());

            if fit == 0 {
                return None;
            }

            let fit = i64::from(fit).checked_mul(i64::from(power.signum()))?;
            i32::try_from(fit).ok()
        }
    }

    /// Get all base units out of the current unit, or `None` if a power
    /// overflows.
    fn base_units(&self) -> Option<(Vec<(Unit, i32)>, Powers)> {
        let mut powers = Powers::default();
        let mut derived = Vec::new();

        for (name, state) in &self.names {
            if name.powers(&mut powers, state.power)? {
                derived.push((*name, state.power));
            }
        }

        Some((derived, powers))
    }

    /// Helper to format a compound unit. This allows for pluralization in the
    /// scenario that this compound unit is composed of a single unit.
    ///
    /// ```
    /// let unit = str::parse::<anything::Compound>("decade/s").unwrap();
    /// assert_eq!(unit.display(true).to_string(), "decades/s");
    /// ```
    pub fn display(&self, pluralize: bool) -> Display<'_> {
        Display {
            this: self,
            pluralize,
        }
    }
}

/// Construct a unit from an iterator of its constituent names and powers.
///
/// ```
/// use anything::{Unit, Compound};
/// use std::iter::FromIterator;
///
/// let a = str::parse::<anything::Compound>("cm/s^2").unwrap();
/// let b = anything::Compound::from_iter([(Unit::Meter, (1, -2)), (Unit::Second, (-2, 0))]);
///
/// assert_eq!(a, b);
/// assert_eq!(a.to_string(), "cm/s²");
/// ```
impl<S> FromIterator<(Unit, S)> for Compound
where
    State: From<S>,
{
    fn from_iter<T: IntoIterator<Item = (Unit, S)>>(iter: T) -> Self {
        let mut names = BTreeMap::new();

        for (unit, state) in iter {
            let state = State::from(state);

            if state.power != 0 {
                names.insert(unit, state);
            }
        }

        Self { names }
    }
}

/// Display helper for [Compound].
///
/// Constructed through [Compound::display].
pub struct Display<'a> {
    this: &'a Compound,
    pluralize: bool,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use std::fmt::Write;

        let mut pluralize = if self.this.names.iter().filter(|e| e.1.power >= 0).count() == 1 {
            self.pluralize
        } else {
            false
        };

        let mut it = self.this.names.iter().filter(|e| e.1.power >= 0).peekable();

        while let Some((base, data)) = it.next() {
            base.display(data, std::mem::take(&mut pluralize)).fmt(f)?;

            if it.peek().is_some() {
                f.write_char('⋅')?;
            }
        }

        if self.this.names.iter().any(|c| c.1.power < 0) {
            write!(f, "/")?;

            let mut it = self.this.names.iter().filter(|e| e.1.power < 0).peekable();

            while let Some((base, data)) = it.next() {
                base.display(data, false).fmt(f)?;

                if it.peek().is_some() {
                    f.write_char('⋅')?;
                }
            }
        }

        Ok(())
    }
}

impl std::str::FromStr for Compound {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let node = Parser::new(s)
            .parse_unit()
            .context(Message::TreeError)
            .map_err(|error| error.with_range(0..s.len()))?;

        let children = match node.children().next_node() {
            Some(node) if node.value() == Syntax::UNIT => node.children(),
            Some(node) => {
                return Err(Error::new(
                    *node.span(),
                    Message::Expected {
                        expected: Syntax::UNIT,
                        actual: node.value(),
                    },
                ))
            }
            None => Default::default(),
        };

        crate::eval::unit(s, children, Default::default())
    }
}

impl fmt::Debug for Compound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Compound")
            .field(&self.display(false).to_string())
            .finish()
    }
}

impl fmt::Display for Compound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.display(false).fmt(f)
    }
}

/// Apply `conversion` to `ratio` for a unit raised to `pow`, or undo it for a
/// negative `pow`. An offset is only applied to an `absolute` value: anywhere
/// else an offset unit is a difference, which converts by its scale alone.
fn apply_conversion(
    pow: i32,
    ratio: &mut Rational,
    conversion: Conversion,
    absolute: bool,
) -> Result<(), CompoundError> {
    match conversion {
        Conversion::Methods(methods) if !absolute => {
            // The conversion is affine, so its scale is the distance between
            // the converted values of 1 and 0.
            let mut one = Rational::integer(1);
            let mut zero = Rational::integer(0);
            (methods.to)(&mut one).ok_or(CompoundError::DivideByZero)?;
            (methods.to)(&mut zero).ok_or(CompoundError::DivideByZero)?;

            *ratio *= bounded_pow(&(one - zero), pow)?;
        }
        Conversion::Offset(..) if !absolute => {}
        Conversion::Methods(methods) => {
            if pow.unsigned_abs() != 1 {
                return Err(CompoundError::Conversion);
            }

            for _ in pow..0 {
                (methods.from)(ratio).ok_or(CompoundError::DivideByZero)?;
            }

            for _ in 0..pow {
                (methods.to)(ratio).ok_or(CompoundError::DivideByZero)?;
            }
        }
        Conversion::Factor(fraction) => {
            if pow != 0 {
                *ratio *= bounded_pow(&fraction_of(fraction)?, pow)?;
            }
        }
        Conversion::Offset(fraction) => {
            if pow.unsigned_abs() != 1 {
                return Err(CompoundError::Conversion);
            }

            if pow != 0 {
                *ratio += fraction_of(fraction)? * Rational::integer(pow);
            }
        }
    }

    Ok(())
}

fn fraction_of(fraction: ConversionFraction) -> Result<Rational, CompoundError> {
    Rational::new(fraction.numer, fraction.denom).ok_or(CompoundError::DivideByZero)
}

/// The factor of an SI `prefix` on a unit raised to `power`.
fn prefix_factor(prefix: i32, power: i32) -> Result<Rational, CompoundError> {
    bounded_pow(&Rational::integer(10), multiply(prefix, power)?)
}

fn bounded_pow(base: &Rational, power: i32) -> Result<Rational, CompoundError> {
    base.bounded_pow(&power.into()).map_err(|e| match e {
        PowError::DivideByZero => CompoundError::DivideByZero,
        PowError::TooLarge => CompoundError::TooLarge,
    })
}

fn add(a: i32, b: i32) -> Result<i32, CompoundError> {
    a.checked_add(b).ok_or(CompoundError::PowerOverflow)
}

fn subtract(a: i32, b: i32) -> Result<i32, CompoundError> {
    a.checked_sub(b).ok_or(CompoundError::PowerOverflow)
}

fn multiply(a: i32, b: i32) -> Result<i32, CompoundError> {
    a.checked_mul(b).ok_or(CompoundError::PowerOverflow)
}

fn negate(a: i32) -> Result<i32, CompoundError> {
    a.checked_neg().ok_or(CompoundError::PowerOverflow)
}
