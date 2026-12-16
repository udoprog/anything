use anything::{Db, Rational};

fn error(expr: &str) -> anything::Error {
    error_in(&Db::in_memory().unwrap(), expr)
}

fn error_in(db: &Db, expr: &str) -> anything::Error {
    evaluate(db, expr).unwrap_err()
}

fn value_in(db: &Db, expr: &str) -> Rational {
    evaluate(db, expr).unwrap().value
}

fn evaluate(db: &Db, expr: &str) -> Result<anything::Numeric, anything::Error> {
    let parsed = anything::parse(expr).unwrap();
    let mut descriptions = Vec::new();
    let mut values = anything::query(&parsed, db, Default::default(), &mut descriptions);
    values.next().unwrap()
}

fn parse_error(expr: &str) -> anything::Error {
    match anything::parse(expr) {
        Ok(..) => panic!("parsing should fail"),
        Err(e) => e,
    }
}

const TOO_LARGE: &str = "number is too large, the limit is about 10000 digits";
const TOO_DEEP: &str = "expression is nested too deeply, the limit is 64 levels";

#[test]
fn test_too_large() {
    let db = Db::in_memory().unwrap();
    let long = "7".repeat(100_000);

    for expr in [
        "1e99999999999",
        "1e4000000000",
        "1e10001",
        "0.5e-10000",
        long.as_str(),
        "2^99999999999",
        "2^-99999999999",
        "2^33220",
        "10^10001",
        "(10^9000)*(10^9000)",
        "(10^9000)/(10^-9000)",
        "round(1/3, 10001)",
        "round(1/3, 2000000000)",
        "round(12345, -2000000000)",
        "1km^700000000 to m^700000000",
        "1km^4000 to m^4000",
        "1mi^100000 to m^100000",
    ] {
        let e = error_in(&db, expr);
        assert_eq!(format!("{e:#}"), TOO_LARGE, "{expr}");
        assert_eq!(e.range(), 0..expr.len(), "{expr}");
    }
}

#[test]
fn test_within_size_limit() {
    let db = Db::in_memory().unwrap();
    let zeros = "0".repeat(100_000);

    for (expr, expected) in [
        ("1^99999999999", Rational::integer(1)),
        ("(-1)^99999999999", Rational::integer(-1)),
        ("(-1)^-99999999998", Rational::integer(1)),
        ("0^99999999999", Rational::integer(0)),
        (format!("1.{zeros}").as_str(), Rational::integer(1)),
        (format!("1{zeros}e-100000").as_str(), Rational::integer(1)),
        (format!("0.{zeros}1e100001").as_str(), Rational::integer(1)),
    ] {
        assert_eq!(value_in(&db, expr), expected, "{expr}");
    }

    let ten = Rational::integer(10);

    for (expr, power) in [
        ("10^10000", 10000),
        ("1e10000", 10000),
        ("1e-10000", -10000),
        ("1km^3000 to m^3000", 9000),
    ] {
        assert_eq!(
            value_in(&db, expr),
            ten.checked_pow(power).unwrap(),
            "{expr}"
        );
    }

    assert_eq!(
        value_in(&db, "2^33219"),
        Rational::integer(2).checked_pow(33219).unwrap()
    );
}

fn nested(open: &str, n: usize) -> String {
    format!("{}1{}", open.repeat(n), ")".repeat(n))
}

#[test]
fn test_too_deep() {
    for expr in [
        nested("(", 65),
        nested("(1+", 65),
        nested("round(", 65),
        format!("{}1", "(".repeat(100_000)),
    ] {
        let e = parse_error(&expr);
        assert_eq!(format!("{e:#}"), TOO_DEEP, "{}", &expr[..10]);
        assert_eq!(e.range().end, expr.len());
    }

    // Groups of different priority nest without parentheses.
    let expr = format!("{}1", "1*1+".repeat(100));
    let e = error(&expr);
    assert_eq!(format!("{e:#}"), TOO_DEEP);
}

#[test]
fn test_within_depth_limit() {
    let db = Db::in_memory().unwrap();

    for (expr, expected) in [
        (nested("(", 64), 1),
        (nested("(1+", 64), 65),
        (nested("round(", 64), 1),
        (format!("{}1", "1*1+".repeat(30)), 31),
    ] {
        assert_eq!(
            value_in(&db, &expr),
            Rational::integer(expected),
            "{}",
            &expr[..10]
        );
    }
}

#[test]
fn test_unit_power_far_from_its_base() {
    let value = crate::query!("1J^1000000000 / 1kg^999999999");
    assert_eq!(value.unit.to_string(), "J⋅m¹⁹⁹⁹⁹⁹⁹⁹⁹⁸/s¹⁹⁹⁹⁹⁹⁹⁹⁹⁸");
}

#[test]
fn test_bad_unit_power() {
    let e = error("1m^99999999999");
    assert_eq!(
        format!("{e:#}"),
        "bad number: number too large to fit in target type"
    );
    assert_eq!(e.range(), 3..14);
}

#[test]
fn test_unmatched_close_paren() {
    for expr in ["1 )", "1 * 2)", "1 * (2 + 3))"] {
        let e = error(expr);
        assert_eq!(format!("{e:#}"), "syntax error", "{expr}");
    }
}

#[test]
fn test_message_without_cause() {
    let e = error("1m / 0");
    assert_eq!(format!("{e:#}"), "divide by zero");
}

#[test]
fn test_parse_rational() {
    let e = "1x".parse::<Rational>().unwrap_err();
    assert_eq!(e.to_string(), "illegal numeric value");
}

#[test]
fn test_divide_by_zero_power() {
    let e = error("0^-1");
    assert_eq!(format!("{e:#}"), "divide by zero");
    assert_eq!(e.range(), 0..4);
}

#[test]
fn test_unit_power_overflow() {
    for expr in [
        // Negating the power of a divided unit.
        "1m/s^-2147483648",
        // Adding to the power of a repeated unit.
        "1m^2147483647 m",
        // Adding the powers of a product.
        "1m^2147483647 * 1m",
        // Scaling the powers of a derived unit.
        "1W^2000000000 to m",
        // Raising a prefix to the power of its unit.
        "1km^2000000000 to m^2000000000",
        // Raising a unit to a power.
        "(1m^2)^2147483647",
        // Raising a unit to a power which does not fit in an i32.
        "(1m)^99999999999",
        "(0m)^99999999999",
    ] {
        let e = error(expr);
        assert_eq!(format!("{e:#}"), "unit power is out of range", "{expr}");
    }
}

#[test]
fn test_unit_with_trailing_input() {
    for unit in ["m-1", "m+1", "m * s", "m)"] {
        assert!(unit.parse::<anything::Compound>().is_err(), "{unit}");
    }

    assert!("m/s^-1 ".parse::<anything::Compound>().is_ok());
}

#[test]
fn test_rational_zero() {
    let zero = Rational::integer(0);
    assert_eq!(Rational::new(1, 0), None);
    assert_eq!(zero.checked_recip(), None);
    assert_eq!(zero.checked_pow(-1), None);
    assert_eq!(Rational::integer(1).checked_div(&zero), None);
}
