use std::num::ParseIntError;
use std::ops::Range;

use syntree::Span;

use crate::compound::Compound;
use crate::db;
use crate::rational::ParseRationalError;
use crate::syntax::parser::Syntax;

/// A facts error.
///
/// Format with `{:#}` to include the causes.
#[derive(because::Error)]
pub struct Error {
    message: Message,
    source: Option<Box<Source>>,
    range: Range<usize>,
}

impl Error {
    /// Get the text range for the current error.
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    pub(crate) fn new(span: Span<u32>, message: Message) -> Self {
        Self::from(message).with_range(span.range())
    }

    pub(crate) fn with_range(mut self, range: Range<usize>) -> Self {
        self.range = range;
        self
    }
}

#[derive(Debug, because::Source)]
enum Source {
    Database(db::Error),
    Tree(syntree::Error),
    ParseRational(ParseRationalError),
    ParseInt(ParseIntError),
}

#[derive(because::Message)]
pub(crate) enum Message {
    #[message("syntax error")]
    SyntaxError,
    #[message("divide by zero")]
    DivideByZero,
    #[message("failed to look up constant")]
    LookupError,
    #[message("illegal operation: {lhs} {op} {rhs}")]
    IllegalOperation {
        op: &'static str,
        lhs: Compound,
        rhs: Compound,
    },
    #[message("conversion from {from} to {to} is not possible")]
    ConversionNotPossible { from: Compound, to: Compound },
    #[message("cannot cast `{from}` to `{to}`")]
    IllegalCast { from: Compound, to: Compound },
    #[message("bad decimal number")]
    ParseRationalError,
    #[message("bad number")]
    BadNumber,
    #[message("unexpected syntax `{kind:?}` (internal error)")]
    Unexpected { kind: Syntax },
    #[message("unexpected syntax `{actual:?}`, expected {expected:?} (internal error)")]
    Expected { actual: Syntax, expected: Syntax },
    #[message("nothing matching `{query}` found in database")]
    Missing { query: Box<str> },
    #[message("unit `{unit}` is not a valid unit")]
    IllegalUnit { unit: Box<str> },
    #[message("missing function `{name}`")]
    MissingFunction { name: Box<str> },
    #[message("bad number of arguments, got {actual} but expected {expected}")]
    ArgumentMismatch { expected: usize, actual: usize },
    #[message("bad argument {argument}")]
    BadArgument { argument: usize },
    #[message("non-finite number in calculation")]
    NonFinite,
    #[message("missing expected node")]
    MissingNode,
    #[message("mismatching prefix for unit `{unit}`; expected {expected} but got {actual}")]
    PrefixMismatch {
        unit: Box<str>,
        expected: i32,
        actual: i32,
    },
    #[message("unit numbers must be `1`")]
    IllegalUnitNumber,
    #[message("the power must not have a unit")]
    IllegalPowerUnit,
    #[message("the power of a number must be an integer")]
    IllegalPowerNonInteger,
    #[message("error when building tree")]
    TreeError,
    #[message("syntax span out of bounds (internal error)")]
    BadSpan,
    #[message("unit power is out of range")]
    PowerOverflow,
    #[message("number is too large, the limit is about 10000 digits")]
    TooLarge,
    #[message("expression is nested too deeply, the limit is {max} levels")]
    TooDeep { max: usize },
}
