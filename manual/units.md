# Units

A quantity is a number followed by its unit, with or without a space in
between:

```text
> any 5km
5 km

> any 3 kilometers
3 km
```

Units can be written with their symbol or their name, and the plural of the
name works too. The [list of units](unit-list.md) has every unit that anything
knows, and all the ways to write them.

## Prefixes

Any unit can be given an SI prefix, from `y` (yocto, 10⁻²⁴) up to `Y` (yotta,
10²⁴). Prefixes are written in front of the symbol, such as `km` or `μs`, or of
the name, such as `kilometer` or `microsecond`:

```text
> any 3 μs to ns
3000 ns

> any 1 megabyte to kB
1000 kB
```

The micro prefix can be written as `μ` (the Greek letter mu) or `µ` (the micro
sign, which keyboards type). The [list of units](unit-list.md#prefixes) has all
of the prefixes.

## Calculating with units

When you add or subtract two quantities they must be of the same kind, and the
answer is in the unit of the first one:

```text
> any 3 km + 200 m
3.2 km

> any 200 m + 3 km
3200 m

> any 1 m + 1 s
error: illegal operation: m + s
  ┌─ <in>:1:1
  │
1 │ 1 m + 1 s
  │ ^^^^^^^^^ illegal operation: m + s
```

When you multiply or divide quantities, their units are multiplied or divided
too. Prefixes are folded into the number, so the answer comes in units without
them, and [`to`](#converting) gets them back:

```text
> any 10 m * 20 m
200 m²

> any 100 km / 2 h
50000 m/hr

> any 100 km / 2 h to km/h
50 km/hr

> any 3N / 10kg
0.3 m/s²
```

A unit can be built from other units, with `*` or a space to multiply, `/` to
divide and `^` for powers:

```text
> any 9.81 kg m/s^2
9.81 kg⋅m/s²

> any '1 kg/m^3 to g/cm^3'
0.001 g/cm³
```

Write a unit like that without spaces around its `/`, and always with a number
in front of it. A word that stands on its own is looked up as a
[fact](facts.md), so in `100 km / h` the `h` is not hours. Write `100 km/h` or
`100 km / 1 h` instead.

## Converting

`to` converts a quantity to another unit of the same kind:

```text
> any 1 mile to km
1.609344 km

> any 100 km/h to m/s
27.777777777777… m/s

> any 6 ft + 2 in to cm
187.96 cm

> any 1 cup to ml
236.5882365 ml
```

The answer to a calculation is given in the units that it was made of, which
are not always the ones that you expect. Use `to` to get the answer in the unit
that you want:

```text
> any 5 V * 2 A
10 kg⋅m²/s³

> any 5 V * 2 A to W
10 W

> any 2000 W * 30 min to kWh
1 hr⋅kW
```

Two quantities are of the same kind if they measure the same thing, so you can
convert between any units of energy, or of speed, but not from meters to
seconds:

```text
> any 1 m to s
error: cannot cast `m` to `s`
  ┌─ <in>:1:1
  │
1 │ 1 m to s
  │ ^^^^^^^^ cannot cast `m` to `s`
```

## Temperatures

Degrees Celsius (`°C`) and Fahrenheit (`°F`) don't start at zero like kelvin
(`K`) does, and converting between them takes that into account:

```text
> any 20 °C to °F
68 °F

> any 300 K to °C
26.85 °C

> any -40 °C to °F
-40 °F
```

## Information

Bytes are written `B`, and take the decimal SI prefixes, so a kilobyte (`kB`)
is a thousand bytes. Binary prefixes like `KiB` are not supported.

```text
> any 1 GB to MB
1000 MB
```
