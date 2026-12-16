#[test]
fn test_temperatures() {
    assert_query!("0°C to °F", 32, fahrenheit);
    assert_query!("0°C to K", 27315 / 100, K);

    assert_query!("0°F to K", 45967 / 180, K);
    assert_query!("32°F to °C", 0, celsius);
    assert_query!("32°F to K", 27315 / 100, K);
}

#[test]
fn test_offset_unit_operations() {
    assert_query!("2 * 2celsius", 4, celsius);
    assert_query!("4celsius / 2", 2, celsius);
    assert_query!("2celsius * 2m", 4, celsius * m);
    assert_query!("2m * 2celsius", 4, m * celsius);
    assert_query!("2fahrenheit * 2m", 4, fahrenheit * m);
    assert_query!("2m * 2fahrenheit", 4, m * fahrenheit);
    assert_query!("2m / 2celsius", 1, m / celsius);
    assert_query!("2celsius / 2celsius", 1);
    assert_query!("2celsius / 2K", 1);
    assert_query!("(2celsius)^1", 2, celsius);
    assert_query!("2celsius to K", 5503 / 20, K);
    assert_query!("2K * 2K", 4, K ^ 2);
}

#[test]
fn test_offset_unit_absolute() {
    // A lone offset unit is a point on its scale.
    assert_query!("2celsius to K", 5503 / 20, K);
    assert_query!("32°F to °C", 0, celsius);
    assert_query!("273.15K to celsius", 0, celsius);
    assert_query!("2celsius + 1celsius", 3, celsius);
}

#[test]
fn test_offset_unit_difference() {
    // Anywhere else an offset unit is a difference on its scale.
    assert_query!("1 / 2celsius to 1/K", 1 / 2, K ^ -1);
    assert_query!("1 / 2fahrenheit to 1/K", 9 / 10, K ^ -1);
    assert_query!("(1/2celsius) * 2celsius", 1);
    assert_query!("(1/2fahrenheit) * 2fahrenheit", 1);
    assert_query!("2m celsius to m K", 2, m * K);
    assert_query!("2m fahrenheit to m K", 10 / 9, m * K);
    assert_query!("2fahrenheit / 1K", 10 / 9);
    assert_query!("(2celsius)^2 to K^2", 4, K ^ 2);
    assert_query!("(2fahrenheit)^2 to K^2", 100 / 81, K ^ 2);
    assert_query!("1 J kg^-1 celsius^-1 to J kg^-1 K^-1", 1, J / kg K);
    assert_query!("1 J kg^-1 fahrenheit^-1 to J kg^-1 K^-1", 9 / 5, J / kg K);
}

#[test]
fn test_offset_unit_product() {
    assert_query!("2celsius * 2celsius", 4, celsius ^ 2);
    assert_query!("(2celsius)^2", 4, celsius ^ 2);
    assert_query!("(2fahrenheit)^-2", 1 / 4, fahrenheit ^ -2);
    assert_query!("(2celsius*m)^2", 4, celsius ^ 2 * m ^ 2);
    assert_query!("2 / 2celsius / 2celsius", 1 / 2, celsius ^ -2);
    assert_query!("2celsius * 2m * 2celsius", 8, celsius ^ 2 * m);
    assert_query!("2celsius * 2fahrenheit", 4, celsius * fahrenheit);
    assert_query!("2celsius * 2K", 4, celsius * K);
    assert_query!("2K * 2celsius", 4, K * celsius);
    assert_query!("2 * 2celsius^2", 4, celsius ^ 2);
    assert_query!("2celsius^2 * 2m", 4, celsius ^ 2 * m);
}
