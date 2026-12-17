# The anything manual

Welcome! **anything** is a calculator for your terminal that knows about units
and facts. You type a question, as you would say it, and `any` answers it with
perfect precision:

```text
> any 3dl to m^3
0.0003 m³

> any population finland / population world
0.000692213478206…
```

It does arithmetic on exact fractions instead of floating point numbers, so
`0.1 + 0.2` is `0.3`. It knows the units of the SI system and a lot of others,
works out what you get when you multiply or divide them, and converts between
them. And it carries a small database of facts, such as the population of every
country and the mass of every planet, which you can use in a calculation like
any other number. Everything happens on your computer: `any` never has to go
online for an answer.

## Getting started

1. [Installing anything](installing.md): one command with the install script,
   or with a package or Cargo if you prefer.
2. [Calculating](calculating.md): numbers, operators, functions, and how answers
   are shown.
3. [Units](units.md): writing quantities with units, and converting between
   them.
4. [Facts](facts.md): looking up facts, and making sure that you got the one
   you meant.

## Reference

5. [The command line](command-line.md): every option that `any` takes, and how
   to keep your shell from getting in the way.
6. [List of units](unit-list.md): every unit and prefix that anything knows.
7. [Using it from Rust](library.md): putting anything in your own program.
8. [Working on anything](contributing.md): updating the data, and adding facts
   and units.
