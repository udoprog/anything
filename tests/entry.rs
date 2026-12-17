use anything::units;
use anything::{Compound, Unit};
use num::ToPrimitive;
use std::iter::FromIterator;

#[macro_export]
macro_rules! query {
    ($expr:expr) => {{
        let db = anything::Db::in_memory().unwrap();
        let options = Default::default();
        let mut descriptions = Vec::new();
        let parsed = anything::parse($expr).unwrap();
        let mut values = anything::query(&parsed, &db, options, &mut descriptions);
        let value = values.next().unwrap().unwrap();
        assert!(values.next().is_none());
        value
    }};
}

#[macro_export]
macro_rules! unit {
    ($expr:expr) => {
        str::parse::<anything::Compound>($expr).unwrap()
    };
}

#[macro_export]
macro_rules! ratio {
    ($a:literal) => {{
        let _a: u128 = $a;
        anything::Rational::integer(_a)
    }};

    ($a:literal / $b:literal) => {{
        let _a: u128 = $a;
        let _b: u128 = $b;
        anything::Rational::new(_a, _b).unwrap()
    }};
}

#[macro_export]
macro_rules! lit {
    ($a:literal $(/ $b:literal)?) => {
        anything::Numeric::new(ratio!($a $(/ $b)*), anything::Compound::empty())
    };

    ($a:literal $(/ $b:literal)? $(, $($tt:tt)*)?) => {
        anything::Numeric::new(
            ratio!($a $(/ $b)*),
            str::parse::<anything::Compound>(concat!($($(stringify!($tt)),*)*)).unwrap()
        )
    };
}

/// Assert that the result of the given query matches the given literal value.
#[macro_export]
macro_rules! assert_query {
    ($query:expr, $($lit:tt)*) => {
        assert_eq!(query!($query), lit!($($lit)*));
    };
}

#[path = "entry/areas.rs"]
mod areas;
#[path = "entry/arithmetic.rs"]
mod arithmetic;
#[path = "entry/energy.rs"]
mod energy;
#[path = "entry/errors.rs"]
mod errors;
#[path = "entry/length.rs"]
mod length;
#[path = "entry/mass.rs"]
mod mass;
#[path = "entry/temperature.rs"]
mod temperature;
#[path = "entry/velocity.rs"]
mod velocity;
#[path = "entry/volume.rs"]
mod volume;

#[test]
fn test_queries() {
    let c = Compound::from_iter([(Unit::Derived(units::velocity::LIGHT_SPEED), (1, 0))]);

    let n = query!("12c");

    assert_eq!(n.unit, c);
    assert_eq!(n.value.to_u32(), Some(12));
}

#[test]
fn test_compound_division() {
    let c = Compound::from_iter([(Unit::Derived(units::VOLT), (-7, 0))]);

    let n = query!("1V^3 / 1V^10");

    assert_eq!(n.unit, c);
    assert_eq!(n.value.to_u32(), Some(1));
}

#[test]
fn test_compound_mul() {
    let n = query!("1Wb*V * 1V");

    assert_eq!(n.unit, unit!("WbV^2"));
    assert_eq!(n.value.to_u32(), Some(1));
}

#[test]
fn test_velocities() {
    let value = query!("10m / 10km/s");
    assert_eq!(value.value, ratio!(10 / 10000));

    let value = query!("10km / 10km/s");
    assert_eq!(value.value, ratio!(1 / 1));

    let value = query!("10km / 1c");
    assert_eq!(value.value, ratio!(5000 / 149896229));
}

#[test]
#[ignore = "fix this at some point cause I don't know right now"]
fn test_multiple_identity_sheds() {
    let expected = query!("0.05c / 500 years * mass of earth to N");

    assert_eq!(expected.value, ratio!(223795069897000000000000000 / 39447));

    let mut alternatives = Vec::new();
    alternatives.push("(0.05c to m/s) / 500years * mass of earth to N");
    alternatives.push("(0.05c to m/s) / (500years to seconds) * mass of earth to N");
    alternatives.push("0.05c / (500years to seconds) * mass of earth to N");
    alternatives.push("(0.05c / 500years to m/s^2) * mass of earth to N");

    for alt in alternatives {
        let _ = query!(alt);
        // assert_eq!(actual, expected, "{} != {}", actual, expected);
    }
}

#[test]
fn test_escaped_queries() {
    assert_eq!(query!("{population finland}"), query!("population finland"));
    assert_eq!(
        query!("{ population finland } / {population world}"),
        query!("population finland / population world")
    );
    assert_eq!(
        query!("2 * {population finland}"),
        query!("2 * population finland")
    );
    assert_eq!(
        query!("{population finland } * 2"),
        query!("population finland * 2")
    );
}

/// Descriptions of the constants used to evaluate the query.
fn used_constants(query: &str) -> Vec<Box<str>> {
    let db = anything::Db::in_memory().unwrap();
    let options = anything::Options::default().describe();
    let mut descriptions = Vec::new();
    let parsed = anything::parse(query).unwrap();
    let mut values = anything::query(&parsed, &db, options, &mut descriptions);
    values.next().unwrap().unwrap();

    descriptions
        .into_iter()
        .map(|anything::Description::Constant(_, c)| c.description)
        .collect()
}

#[test]
fn test_ambiguous_lookup_is_deterministic() {
    // Several satellites match the prefix `ca` equally well.
    for query in ["ca * 2", "{ca} * 2"].repeat(4) {
        let used = used_constants(query);
        assert_eq!(used, ["Mass of the satellite Carme".into()], "{query}");
    }
}

#[test]
fn test_exact_tokens_rank_above_prefixes() {
    for (query, expected) in [
        ("c * 2", "The speed of light (1c)"),
        ("{G} * 2", "The gravitational constant (G)"),
        ("light * 2", "The speed of light (1c)"),
        ("e * 2", "Euler's number"),
        ("population finland", "Population of Finland in 2023"),
        ("population world", "Population of World in 2023"),
        ("mass of earth", "Mass of Earth"),
    ] {
        assert_eq!(used_constants(query), [expected.into()], "{query}");
    }
}

#[test]
fn test_lookups_ignore_punctuation() {
    for (query, expected) in [
        (
            "population côte d'ivoire",
            "Population of Côte d'Ivoire in 2023",
        ),
        (
            "population cote divoire",
            "Population of Côte d'Ivoire in 2023",
        ),
        (
            "{population guinea-bissau}",
            "Population of Guinea-Bissau in 2023",
        ),
        ("population turkiye", "Population of Türkiye in 2023"),
    ] {
        assert_eq!(used_constants(query), [expected.into()], "{query}");
    }
}

#[test]
fn test_small_populations() {
    // Populations are given in thousands, and used to be rounded down to
    // whole thousands for each age.
    assert_query!("population falkland islands", 3498);
}

#[test]
fn test_whitespace_around_parentheses() {
    assert_query!("(1 + 2 )", 3);
    assert_query!("( 1 )", 1);
    assert_query!("( 1 + 2)*3", 9);
    assert_query!(" (1 + 2)", 3);
    assert_query!("1 + (2 * 3)", 7);
    assert_query!("2 * (10 + 1)", 22);
    assert_query!("2 * (3m)", 6, m);
    assert_query!("round(1.5 )", 2);
    assert_query!("round( 1.25 , 1 )", 13 / 10);
}

#[test]
fn test_times() {
    assert_query!("1s + 59s to min", 1, min);
    assert_query!("5min + 55min to hour", 1, hr);
    assert_query!("5hours + 19hours to days", 1, days);
    assert_query!("5days + 25days to months", 480 / 487, months);
    assert_query!("1month + 11months to years", 1, years);
    assert_query!("4year + 6years to decades", 1, decades);
    assert_query!("4decades + 6decades to centuries", 1, centuries);
}

#[test]
fn test_relaxed_parser() {
    assert_query!("1 newton second", 1, Ns);
    assert_query!("1 newton^2 second / 1 second", 1, N ^ 2);
}

#[test]
fn test_smallest_unit_power() {
    let value = query!("1m^-2147483648");
    assert_eq!(value.unit.to_string(), "/m²¹⁴⁷⁴⁸³⁶⁴⁸");
}

#[test]
fn test_unit_raised_to_power() {
    assert_query!("(2m)^2", 4, m ^ 2);
    assert_query!("(2m)^1", 2, m);
    assert_query!("(2m)^0", 1);
    assert_query!("(2m)^-1", 1 / 2, m ^ -1);
    assert_query!("(0m)^2", 0, m ^ 2);
    assert_query!("(0m)^0", 1);
    assert_query!("(2m^2)^3", 8, m ^ 6);
    assert_query!("(2m/s)^2", 4, m ^ 2 / s ^ 2);
    assert_query!("(2km)^2", 4, km ^ 2);
    assert_query!("(2km)^2 to m^2", 4000000, m ^ 2);
    assert_query!("(2N)^2", 4, N ^ 2);
}

#[test]
fn test_unit_power_of_zero() {
    assert_query!("1m^0", 1);
    assert_query!("1m^0 + 1", 2);
    assert_query!("2^(1m^0)", 2);
    assert_query!("3m/s^0", 3, m);
    assert_query!("1m^0 to s", 1, s);
    assert_query!("1 to s", 1, s);
}

#[test]
fn test_exponent_on_repeated_unit() {
    assert_query!("1m m^2", 1, m ^ 3);
    assert_query!("1m m^0", 1, m);
    assert_query!("1m^2 m^-2", 1);
    assert_query!("1m/m^1", 1);
    assert_query!("1m/s s^2", 1, m / s ^ 3);
}

#[test]
fn test_chained_unit_division() {
    assert_query!("1m/s/s", 1, m / s ^ 2);
    assert_query!("9.8 m/s/s to m/s^2", 98 / 10, m / s ^ 2);
    assert_query!("1m/s/s^2", 1, m / s ^ 3);
    assert_query!("1m/s s^2", 1, m / s ^ 3);
    assert_query!("1 kg m/s/s", 1, kg * m / s ^ 2);
}

#[test]
fn test_round_to_decimals() {
    assert_query!("round(1.2345, 2)", 123 / 100);
}

#[test]
fn test_floor_and_ceil() {
    assert_query!("floor(1.5)", 1);
    assert_query!("ceil(1.5)", 2);
    assert_query!("floor(2)", 2);
    assert_query!("ceil(2)", 2);

    // Expected values are offset since literals cannot be negative.
    assert_query!("floor(-1.5) + 2", 0);
    assert_query!("ceil(-1.5) + 2", 1);
    assert_query!("floor(-0.5) + 1", 0);
    assert_query!("ceil(-0.5)", 0);
    assert_query!("floor(-2) + 2", 0);
    assert_query!("ceil(-2) + 2", 0);
}

#[test]
fn test_sign_without_spaces() {
    assert_query!("10+1", 11);
    assert_query!("10-1", 9);
    assert_query!("10+2", 12);
    assert_query!("2*(10+1)", 22);
    assert_query!("(10)-1", 9);
    assert_query!("10--1", 11);
    assert_query!("10+-1", 9);
    assert_query!("10m-1m", 9, m);
    assert_query!("population finland-1 - population finland + 2", 1);
}

#[test]
fn test_signed_numbers() {
    // Expected values are offset since literals cannot be negative.
    assert_query!("-1 + 2", 1);
    assert_query!("2 * -3 + 7", 1);
    assert_query!("(-1) + 2", 1);
    assert_query!("round(1.25, -0)", 1);
    assert_query!("2^-1", 1 / 2);
    assert_query!("1e-3", 1 / 1000);
    assert_query!("1e-3+1", 1001 / 1000);
}
