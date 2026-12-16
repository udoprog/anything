use num::bigint::Sign;
use num::{Signed, ToPrimitive, Zero};
use syntree::node::Children;
use syntree::{FlavorDefault, Node, Span};

use crate::compound::{Compound, UpdateError};
use crate::error::{Error, Message};
use crate::numeric::Numeric;
use crate::query::Description;
use crate::rational::Rational;
use crate::syntax::parser::Syntax;
use crate::unit::Unit;
use crate::unit_parser::UnitParser;
use crate::{db, Query};
use because::Context as _;

use Message::*;
use Syntax::*;

type Result<T, E = Error> = std::result::Result<T, E>;

mod builtin;

/// Built-in function to use.
pub(crate) type BuiltIn = fn(Span<u32>, Vec<Numeric>) -> Result<Numeric>;

/// Try to look up a built-in function.
pub(crate) fn builtin(name: &str) -> Option<BuiltIn> {
    let builtin: BuiltIn = match name {
        "sin" => builtin::sin,
        "cos" => builtin::cos,
        "round" => builtin::round,
        "floor" => builtin::floor,
        "ceil" => builtin::ceil,
        _ => return None,
    };

    Some(builtin)
}

/// The part of `source` covered by `span`.
pub(crate) fn source_of(source: &str, span: Span<u32>) -> Result<&str> {
    source
        .get(span.range())
        .ok_or_else(|| Error::new(span, BadSpan))
}

/// A context.
pub struct Context {}

impl Context {
    /// Construct a new empty context.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Bias {
    #[allow(unused)]
    acceleration_bias: bool,
}

impl Bias {
    /// Coerce the current bias to work with acceleration bias.
    fn with_acceleration_bias(self, acceleration_bias: bool) -> Self {
        Self { acceleration_bias }
    }
}

fn add(span: Span<u32>, a: Numeric, mut b: Numeric) -> Result<Numeric> {
    match a.unit.factor(&b.unit, &mut b.value) {
        Ok(true) => Ok(Numeric::new(a.value + b.value, a.unit)),
        Ok(false) => Err(Error::new(
            span,
            IllegalOperation {
                op: "+",
                lhs: a.unit,
                rhs: b.unit,
            },
        )),
        Err(e) => Err(Error::new(span, e.into_message(a.unit, b.unit))),
    }
}

fn sub(span: Span<u32>, a: Numeric, mut b: Numeric) -> Result<Numeric> {
    match a.unit.factor(&b.unit, &mut b.value) {
        Ok(true) => Ok(Numeric::new(a.value - b.value, a.unit)),
        Ok(false) => Err(Error::new(
            span,
            IllegalOperation {
                op: "-",
                lhs: a.unit,
                rhs: b.unit,
            },
        )),
        Err(e) => Err(Error::new(span, e.into_message(a.unit, b.unit))),
    }
}

fn div(span: Span<u32>, mut a: Numeric, mut b: Numeric) -> Result<Numeric> {
    let unit = match a.unit.mul(&b.unit, -1, &mut a.value, &mut b.value) {
        Ok(unit) => unit,
        Err(e) => return Err(Error::new(span, e.into_message(a.unit, b.unit))),
    };

    let value = a
        .value
        .checked_div(&b.value)
        .ok_or_else(|| Error::new(span, DivideByZero))?;

    Ok(Numeric::new(value, unit))
}

fn mul(span: Span<u32>, mut a: Numeric, mut b: Numeric) -> Result<Numeric> {
    let unit = match a.unit.mul(&b.unit, 1, &mut a.value, &mut b.value) {
        Ok(unit) => unit,
        Err(e) => return Err(Error::new(span, e.into_message(a.unit, b.unit))),
    };

    Ok(Numeric::new(a.value * b.value, unit))
}

fn pow(span: Span<u32>, base: Numeric, pow: Numeric) -> Result<Numeric> {
    if !pow.unit.is_empty() {
        return Err(Error::new(span, IllegalPowerUnit));
    }

    if !pow.value.is_integer() {
        return Err(Error::new(span, IllegalPowerNonInteger));
    }

    // A plain number takes any exponent, a unit only one its powers can hold.
    let unit = if base.unit.is_empty() {
        base.unit
    } else {
        let n = pow
            .value
            .numer()
            .to_i32()
            .ok_or_else(|| Error::new(span, PowerOverflow))?;

        match base.unit.pow(n) {
            Ok(unit) => unit,
            Err(e) => {
                return Err(Error::new(
                    span,
                    e.into_message(base.unit, Compound::empty()),
                ))
            }
        }
    };

    if pow.value.is_zero() {
        return Ok(Numeric::new(Rational::integer(1), unit));
    }

    if base.value.is_zero() && pow.value.numer().is_positive() {
        return Ok(Numeric::new(base.value, unit));
    }

    let mut value = Rational::integer(1);
    let mut pow = pow.value.numer().clone();
    let sign = pow.signum();

    let b = match sign.sign() {
        Sign::Minus => base
            .value
            .checked_recip()
            .ok_or_else(|| Error::new(span, DivideByZero))?,
        _ => base.value,
    };

    while !pow.is_zero() {
        value *= &b;
        pow -= &sign;
    }

    Ok(Numeric::new(value, unit))
}

/// Parse a unit.
pub(crate) fn unit(
    source: &str,
    mut nodes: Children<'_, Syntax, FlavorDefault>,
    _bias: Bias,
) -> Result<Compound> {
    let mut current: i32 = 1;
    let mut compound = Compound::default();
    // The last unit is held back since a following `^` applies to it alone.
    let mut last: Option<Occurrence<'_>> = None;

    while let Some(node) = nodes.next_node() {
        match node.value() {
            NUMBER => {
                let power = str::parse::<i32>(source_of(source, *node.span())?)
                    .context(BadNumber)
                    .map_err(|error| error.with_range(node.span().range()))?;

                if power != 1 {
                    return Err(Error::new(*node.span(), IllegalUnitNumber));
                }
            }
            WORD => {
                let unit = source_of(source, *node.span())?;
                let mut parser = UnitParser::new(unit);

                while let Some(result) = parser.next().transpose() {
                    let (prefix, name) = match result {
                        Ok(out) => out,
                        Err(unit) => {
                            return Err(Error::new(
                                *node.span(),
                                IllegalUnit { unit: unit.into() },
                            ));
                        }
                    };

                    let next = Occurrence {
                        name,
                        prefix,
                        power: current,
                        unit,
                        span: *node.span(),
                    };

                    if let Some(last) = last.replace(next) {
                        last.add_to(&mut compound)?;
                    }
                }
            }
            OP_POWER => {
                let (kind, span) = match (last.take(), nodes.next_node()) {
                    (Some(mut last), Some(node)) if node.value() == NUMBER => {
                        let span = node.span();

                        let power = str::parse::<i32>(source_of(source, *span)?)
                            .context(BadNumber)
                            .map_err(|error| error.with_range(span.range()))?;

                        last.power = power
                            .checked_mul(current)
                            .ok_or_else(|| Error::new(*span, PowerOverflow))?;

                        last.add_to(&mut compound)?;
                        continue;
                    }
                    (_, Some(node)) => (node.value(), *node.span()),
                    _ => (node.value(), *node.span()),
                };

                return Err(Error::new(span, Unexpected { kind }));
            }
            OP_DIV => {
                current = if current == 1 { -1 } else { 1 };
            }
            WHITESPACE | OP_MUL => {}
            kind => {
                return Err(Error::new(*node.span(), Unexpected { kind }));
            }
        }
    }

    if let Some(last) = last {
        last.add_to(&mut compound)?;
    }

    Ok(compound)
}

/// A single mention of a unit.
struct Occurrence<'a> {
    name: Unit,
    prefix: i32,
    power: i32,
    unit: &'a str,
    span: Span<u32>,
}

impl Occurrence<'_> {
    fn add_to(self, compound: &mut Compound) -> Result<()> {
        let Err(error) = compound.update(self.name, self.power, self.prefix) else {
            return Ok(());
        };

        let message = match error {
            UpdateError::PrefixMismatch { expected } => PrefixMismatch {
                unit: self.unit.into(),
                expected,
                actual: self.prefix,
            },
            UpdateError::PowerOverflow => PowerOverflow,
        };

        Err(Error::new(self.span, message))
    }
}

/// Helper to delay evaluation of a syntax node so that we can modify its bias.
enum DelayedEval<'a> {
    Node(Node<'a, Syntax, FlavorDefault>),
    Numeric(Numeric),
}

impl DelayedEval<'_> {
    fn eval(self, q: &mut Query<'_>, bias: Bias) -> Result<Numeric> {
        match self {
            DelayedEval::Node(node) => eval(q, node, bias),
            DelayedEval::Numeric(numeric) => Ok(numeric),
        }
    }
}

fn number(q: &Query<'_>, span: Span<u32>) -> Result<Rational> {
    str::parse::<Rational>(q.source(span)?)
        .context(ParseRationalError)
        .map_err(|error| error.with_range(span.range()))
}

/// Evaluate the given syntax node.
pub fn eval(
    q: &mut Query<'_>,
    node: Node<'_, Syntax, FlavorDefault>,
    bias: Bias,
) -> Result<Numeric> {
    match node.value() {
        OPERATION => {
            let mut it = node.children().skip_tokens();

            let base = match it.next() {
                Some(base) => base,
                None => return Err(Error::new(*node.span(), MissingNode)),
            };

            let mut base = DelayedEval::Node(base);

            while let (Some(op), Some(rhs)) = (it.next(), it.next()) {
                let op = match op.value() {
                    OP_ADD => add,
                    OP_SUB => sub,
                    OP_DIV => div,
                    OP_MUL | OP_IMPLICIT_MUL => mul,
                    OP_POWER => pow,
                    OP_CAST => {
                        let rhs = unit(q.source_as_str(), rhs.children(), bias)?;

                        let mut lhs =
                            base.eval(q, bias.with_acceleration_bias(rhs.is_acceleration()))?;

                        match rhs.factor(&lhs.unit, &mut lhs.value) {
                            Ok(true) => {}
                            Ok(false) => {
                                return Err(Error::new(
                                    *node.span(),
                                    IllegalCast {
                                        from: lhs.unit,
                                        to: rhs,
                                    },
                                ));
                            }
                            Err(e) => {
                                return Err(Error::new(*node.span(), e.into_message(lhs.unit, rhs)))
                            }
                        }

                        base = DelayedEval::Numeric(Numeric::new(lhs.value, rhs));
                        continue;
                    }
                    ERROR => return Err(Error::new(*op.span(), SyntaxError)),
                    kind => {
                        return Err(Error::new(*op.span(), Unexpected { kind }));
                    }
                };

                let rhs = eval(q, rhs, bias)?;
                let b = base.eval(q, bias)?;

                base = DelayedEval::Numeric(op(*node.span(), b, rhs)?);
            }

            let numeric = base.eval(q, bias)?;
            Ok(numeric)
        }
        NUMBER => {
            let number = number(q, *node.span())?;
            Ok(Numeric::new(number, Compound::empty()))
        }
        WITH_UNIT => {
            let mut nodes = node.children();

            let value = match nodes.next() {
                Some(number) if number.value() == NUMBER => number,
                Some(number) => return Err(Error::new(number.span(), Unexpected { kind: NUMBER })),
                None => return Err(Error::new(*node.span(), MissingNode)),
            };

            let unit_node = match nodes.next_node() {
                Some(unit) if unit.value() == UNIT => unit,
                Some(unit) => {
                    return Err(Error::new(
                        *unit.span(),
                        Expected {
                            expected: UNIT,
                            actual: unit.value(),
                        },
                    ))
                }
                None => return Err(Error::new(*node.span(), MissingNode)),
            };

            let value = number(q, value.span())?;
            let unit = unit(q.source_as_str(), unit_node.children(), bias)?;
            Ok(Numeric::new(value, unit))
        }
        SENTENCE | WORD => {
            let s = q.source(*node.span())?;

            let m = match q
                .db
                .lookup(s)
                .context(LookupError)
                .map_err(|error| error.with_range(node.span().range()))?
            {
                Some(m) => m,
                None => return Err(Error::new(*node.span(), Missing { query: s.into() })),
            };

            match m {
                db::Match::Constant(c) => {
                    if q.options.describe {
                        q.descriptions
                            .push(Description::Constant(s.into(), c.clone()));
                    }

                    Ok(Numeric::new(c.value.clone(), c.unit))
                }
            }
        }
        PERCENTAGE => {
            let token = match node.first() {
                Some(number) if number.value() == NUMBER => number,
                Some(node) => return Err(Error::new(node.span(), Unexpected { kind: NUMBER })),
                _ => return Err(Error::new(*node.span(), Unexpected { kind: NUMBER })),
            };

            let number = number(q, token.span())?;
            let number = number
                .checked_div(&Rational::integer(100))
                .ok_or_else(|| Error::new(*node.span(), DivideByZero))?;

            Ok(Numeric::new(number, Compound::empty()))
        }
        FN_CALL => {
            let mut it = node.children().skip_tokens();

            let name = match it.next() {
                Some(name) if name.value() == FN_NAME => name,
                _ => return Err(Error::new(*node.span(), Unexpected { kind: FN_NAME })),
            };

            let arguments = match it.next() {
                Some(arguments) if arguments.value() == FN_ARGUMENTS => arguments,
                _ => return Err(Error::new(*node.span(), Unexpected { kind: FN_ARGUMENTS })),
            };

            let name = q.source(*name.span())?;

            let mut args = Vec::new();

            for node in arguments.children().skip_tokens() {
                args.push(eval(q, node, bias)?);
            }

            if let Some(builtin) = builtin(name) {
                return builtin(*node.span(), args);
            }

            Err(Error::new(
                *node.span(),
                MissingFunction { name: name.into() },
            ))
        }
        ERROR => Err(Error::new(*node.span(), SyntaxError)),
        kind => Err(Error::new(*node.span(), Unexpected { kind })),
    }
}
