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
    assert_query!("2celsius / 2K", 5503 / 40);
    assert_query!("(2celsius)^1", 2, celsius);
    assert_query!("2celsius to K", 5503 / 20, K);
    assert_query!("2K * 2K", 4, K ^ 2);
}
