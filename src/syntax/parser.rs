use std::collections::VecDeque;

use because::Context as _;
use syntree::pointer::PointerU32;
use syntree::{Builder, Checkpoint, FlavorDefault, Span, Tree};

use crate::error::{Error, Message};
use crate::eval::MAX_DEPTH;
use crate::syntax::grammar;
use crate::syntax::lexer::{Lexer, Token};

type Result<T, E = syntree::Error> = std::result::Result<T, E>;

/// Exact skip performed or to perform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Skip(usize);

impl Skip {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);
}

/// The kind of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Syntax {
    /// An expression whitespace.
    WHITESPACE,
    /// `*`.
    STAR,
    /// `**`.
    STARSTAR,
    /// `/`.
    SLASH,
    /// `+`.
    PLUS,
    /// `-`.
    DASH,
    /// `^`.
    CARET,
    /// `,`.
    COMMA,
    /// Open delimiter.
    OPEN_PAREN,
    /// Close delimiter.
    CLOSE_PAREN,
    /// Open brace.
    OPEN_BRACE,
    /// Close brace.
    CLOSE_BRACE,
    /// The `to` keyword.
    TO,
    /// A word.
    WORD,
    /// A sentence of words.
    SENTENCE,
    /// A number.
    NUMBER,
    /// A number with a unit.
    WITH_UNIT,
    /// A unit.
    UNIT,

    /// The name of the function being called.
    FN_NAME,
    /// The arguments to the function being called.
    FN_ARGUMENTS,
    /// A function call.
    FN_CALL,

    /// A percentage expression.
    PERCENTAGE,

    /// Cast values.
    OP_CAST,
    /// Add values.
    OP_ADD,
    /// Subtract values.
    OP_SUB,
    /// Implicit multiplication.
    OP_IMPLICIT_MUL,
    /// Multiplication.
    OP_MUL,
    /// Divide values.
    OP_DIV,
    /// Power operation.
    OP_POWER,

    /// An operator in an operation.
    OPERATOR,
    /// An operation between two values.
    OPERATION,
    /// An error marker.
    ERROR,
    /// End of input.
    EOF,
}

use Syntax::*;

/// A parser.
pub struct Parser<'a> {
    lexer: Lexer<'a>,
    builder: Builder<Syntax, FlavorDefault>,
    buf: VecDeque<Token>,
    len: usize,
    /// Bytes consumed so far.
    offset: usize,
    /// How many operations are being parsed inside each other, the outermost
    /// one not counting as nested.
    depth: usize,
    /// Where the input became too deeply nested to parse.
    too_deep: Option<Span<u32>>,
}

impl<'a> Parser<'a> {
    /// Construct a new parser.
    pub fn new(source: &'a str) -> Parser<'a> {
        Self {
            lexer: Lexer::new(source),
            builder: Builder::new_with(),
            buf: VecDeque::new(),
            len: source.len(),
            offset: 0,
            depth: 0,
            too_deep: None,
        }
    }

    /// Consume and parse a root node.
    pub fn parse_root(mut self) -> Result<Tree<Syntax, FlavorDefault>> {
        grammar::root(&mut self)?;
        self.builder.build()
    }

    /// Consume and parse a root node, refusing input nested too deeply.
    pub(crate) fn parse_root_bounded(mut self) -> Result<Tree<Syntax, FlavorDefault>, Error> {
        let range = 0..self.len;

        grammar::root(&mut self)
            .context(Message::TreeError)
            .map_err(|error| error.with_range(range.clone()))?;

        if let Some(span) = self.too_deep {
            return Err(Error::new(span, Message::TooDeep { max: MAX_DEPTH }));
        }

        self.builder
            .build()
            .context(Message::TreeError)
            .map_err(|error| error.with_range(range))
    }

    /// Enter a nested operation, or consume the rest of the input and return
    /// `false` if it is nested too deeply.
    pub(crate) fn enter(&mut self) -> Result<bool> {
        if self.depth <= MAX_DEPTH {
            self.depth = self.depth.saturating_add(1);
            return Ok(true);
        }

        let start = self.offset;
        self.bump_until(EOF)?;

        if self.too_deep.is_none() {
            let start = u32::try_from(start).unwrap_or(u32::MAX);
            let end = u32::try_from(self.offset).unwrap_or(u32::MAX);
            self.too_deep = Some(Span::new(start, end));
        }

        Ok(false)
    }

    /// Leave an operation entered with [Parser::enter].
    pub(crate) fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    /// Consume and parse a unit node.
    pub fn parse_unit(mut self) -> Result<Tree<Syntax, FlavorDefault>> {
        let c = self.checkpoint()?;
        let unit = grammar::unit(&mut self, Skip::ZERO)?;
        let skip = self.count_skip();

        // The whole input has to be a unit, so `m-1` is not read as `m`.
        if unit.is_none() || self.nth(skip, 0) != EOF {
            self.bump_until(EOF)?;
            self.close_at(c, ERROR)?;
        }

        self.builder.build()
    }

    pub(crate) fn eat(&mut self, skip: Skip, expected: &[Syntax]) -> Result<bool> {
        for (n, k) in expected.iter().enumerate() {
            if self.nth(skip, n) != *k {
                return Ok(false);
            }
        }

        self.skip(skip)?;

        for _ in 0..expected.len() {
            self.bump()?;
        }

        Ok(true)
    }

    /// Bump until the given syntax kind has been reached (or the whole parses
    /// has been consumed).
    pub(crate) fn bump_until(&mut self, kind: Syntax) -> Result<()> {
        while let Some(node) = self.get(0) {
            self.bump()?;

            if node.kind == kind {
                break;
            }
        }

        Ok(())
    }

    pub(crate) fn checkpoint(&mut self) -> Result<Checkpoint<PointerU32>> {
        self.builder.checkpoint()
    }

    pub(crate) fn bump_node(&mut self, kind: Syntax) -> Result<()> {
        self.builder.open(kind)?;
        self.bump()?;
        self.builder.close()?;
        Ok(())
    }

    pub(crate) fn close_at(&mut self, c: Checkpoint<PointerU32>, kind: Syntax) -> Result<()> {
        self.builder.close_at(c, kind)?;
        Ok(())
    }

    pub(crate) fn error_node_at(&mut self, c: Checkpoint<PointerU32>) -> Result<()> {
        self.builder.close_at(c, ERROR)?;
        Ok(())
    }

    /// Fill the buffer up until the size of `n`.
    fn fill(&mut self, n: usize) {
        while self.buf.len() <= n {
            match self.lexer.next() {
                Some(t) => {
                    self.buf.push_back(t);
                }
                None => break,
            }
        }
    }

    fn get(&mut self, n: usize) -> Option<Token> {
        self.fill(n);
        self.buf.get(n).copied()
    }

    pub(crate) fn skip(&mut self, skip: Skip) -> Result<()> {
        for _ in 0..skip.0 {
            self.bump()?;
        }

        Ok(())
    }

    pub(crate) fn nth(&mut self, skip: Skip, n: usize) -> Syntax {
        match self.get(skip.0.saturating_add(n)) {
            Some(t) => t.kind,
            None => EOF,
        }
    }

    pub(crate) fn bump(&mut self) -> Result<()> {
        if let Some(t) = self.get(0) {
            self.builder.token(t.kind, t.len)?;
            self.buf.pop_front();
            self.offset = self.offset.saturating_add(t.len);
        }

        Ok(())
    }

    pub fn count_skip(&mut self) -> Skip {
        let mut n = 0;

        while let Some(WHITESPACE) = self.get(n).map(|t| t.kind) {
            n = n.saturating_add(1);
        }

        Skip(n)
    }
}
