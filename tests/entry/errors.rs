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
fn test_message_without_cause() {
    let e = error("1m / 0");
    assert_eq!(format!("{e:#}"), "divide by zero");
}

#[test]
fn test_parse_rational() {
    let e = "1x".parse::<Rational>().unwrap_err();
    assert_eq!(e.to_string(), "illegal numeric value");
}
