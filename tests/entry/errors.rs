use anything::{Db, Rational};

fn error(expr: &str) -> anything::Error {
    let db = Db::in_memory().unwrap();
    let parsed = anything::parse(expr).unwrap();
    let mut descriptions = Vec::new();
    let mut values = anything::query(&parsed, &db, Default::default(), &mut descriptions);
    values.next().unwrap().unwrap_err()
}

#[test]
fn test_bad_decimal_number() {
    let e = error("1e99999999999");
    assert_eq!(e.to_string(), "bad decimal number");
    assert_eq!(
        format!("{e:#}"),
        "bad decimal number: illegal numeric value"
    );
    assert_eq!(e.range(), 0..13);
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
fn test_offset_unit_product() {
    for (expr, unit) in [
        ("2celsius * 2celsius", "°C"),
        ("(2celsius)^2", "°C"),
        ("(2fahrenheit)^-2", "°F"),
        ("(2celsius*m)^2", "°C"),
        ("2 / 2celsius / 2celsius", "°C"),
        ("2celsius * 2m * 2celsius", "°C"),
        // Another temperature squares it just as much.
        ("2celsius * 2fahrenheit", "°F"),
        ("2celsius * 2K", "°C"),
        ("2K * 2celsius", "°C"),
        // A written power cannot be multiplied either.
        ("2 * 2celsius^2", "°C"),
        ("2celsius^2 * 2m", "°C"),
    ] {
        let e = error(expr);
        assert_eq!(
            format!("{e:#}"),
            format!("cannot raise or multiply offset unit `{unit}`"),
            "{expr}"
        );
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
