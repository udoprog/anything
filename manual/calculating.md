# Calculating

Give `any` an expression, and it prints the answer:

```text
> any 2 + 3
5

> any 1 / 8
0.125
```

Everything after `any` is read as one expression, so you can write it with or
without spaces. Some characters, like `*`, `(` and `^`, mean something to your
shell, so it is best to put an expression that uses them in quotes:

```text
> any '(2 + 3) * 4'
20
```

See [the command line](command-line.md#quoting) for more about that.

## Perfect precision

anything does its arithmetic on fractions, with integers that grow as large as
they need to. It never rounds anything along the way, so the answers that you
get are exact:

```text
> any 0.1 + 0.2
0.3

> any '1/3 * 3'
1
```

A number that has more digits than fit is shown cut short, with a `…` where
the rest of its digits would be. `--exact` shows the exact fraction instead:

```text
> any 1 / 7
0.142857142857…

> any --exact 1 / 7
1/7

> any --exact 0.75
3/4
```

Very large and very small numbers are shown with an exponent, where `e14`
means *times 10 to the power of 14*:

```text
> any '10^14'
1e14

> any '2^-40'
9.09494701772…e-13

> any '2^1000'
1.071508607186…e301
```

The only things that are not exact are the [functions](#functions) `sin` and
`cos`, the mathematical constants `pi`, `tau` and `e` which are only known to
ten decimals, and the [facts](facts.md) that were measured.

## Numbers

Numbers are written with a `.` for decimals and can have an exponent, so
`1.5e3` is `1500` and `2.5e-3` is `0.0025`. A `%` divides a number by a
hundred:

```text
> any 1.5e3
1500

> any .5
0.5

> any '20% * 80'
16
```

Don't group the digits of large numbers: `1,000` is not a number, and neither
is `1 000`.

## Operators

These are the operators, from the one that binds the hardest to the one that
binds the least:

| Operator  | Meaning                                           |
|-----------|---------------------------------------------------|
| `^`, `**` | Raise to a power, such as `2^10`.                 |
| `*`, `/`  | Multiply and divide.                              |
| `+`, `-`  | Add and subtract.                                 |
| `to`      | Convert to a unit, see [Units](units.md#converting). |

Operators of the same priority are worked out from left to right, so
`10 - 2 - 3` is `5`, and so is `2^3^2` which is `(2^3)^2`, or `64`. Use
parentheses to say what you mean:

```text
> any '2 + 3 * 4'
14

> any '(2 + 3) * 4'
20

> any '2^(3^2)'
512
```

A power has to be an integer, which can be negative:

```text
> any '2^-2'
0.25

> any '2^0.5'
error: the power of a number must be an integer
  ┌─ <in>:1:1
  │
1 │ 2^0.5
  │ ^^^^^ the power of a number must be an integer
```

## Functions

A function is called with its arguments in parentheses, separated by commas.
These are the functions that there are:

| Function          | What it does                                                    |
|-------------------|-----------------------------------------------------------------|
| `round(x)`        | Rounds to the nearest integer, away from zero at a half.        |
| `round(x, n)`     | Rounds to `n` decimals, or to tens, hundreds and so on if `n` is negative. |
| `floor(x)`        | Rounds down.                                                    |
| `ceil(x)`         | Rounds up.                                                      |
| `sin(x)`, `cos(x)`| The sine and cosine of an angle in radians.                     |

```text
> any 'round(pi, 2)'
3.14

> any 'round(1234, -2)'
1200

> any 'floor(-1.5)'
-2
```

Functions keep the unit of what they are given, so `round(1.6 km)` is `2 km`.

## Constants

A few mathematical constants are known by name: `pi` or `π`, `tau` or `τ`, and
`e`, Euler's number:

```text
> any '2 * pi'
6.283185307

> any 'e^2'
7.389056098609…
```

These are [facts](facts.md) like any other, so `pi` can also be written as
`{pi}`. Write the multiplication out, as in `2 * pi`: in `2pi` the `pi` would be
read as a unit.

## When something is wrong

If `any` can't make sense of an expression, it points out where the problem is:

```text
> any '1 / 0'
error: divide by zero
  ┌─ <in>:1:1
  │
1 │ 1 / 0
  │ ^^^^^ divide by zero

> any 1 m + 1 s
error: illegal operation: m + s
  ┌─ <in>:1:1
  │
1 │ 1 m + 1 s
  │ ^^^^^^^^^ illegal operation: m + s
```
