# Facts

anything has a small database of facts, and a fact can be used anywhere that a
number can. Ask for one by describing it in a few words:

```text
> any population sweden
10551519

> any earth mass
5.97e24 kg

> any speed of light
1 c
```

Facts come with their units, so you can calculate with them like with any other
quantity:

```text
> any earth mass / moon mass
81.271052924644…

> any 1 au / speed of light to min
8.316746397269… min

> any 75 kg * standard gravity to N
735.49875 N
```

## Finding the fact you mean

The words are matched against the words that each fact is known by, in any
order, and with or without accents, so `population sweden` and `sweden
population` are the same fact. Words that aren't whole can match the start of a
word, so `pop sweden` works too.

The best match is always used, even when it is not a very good one. To see
which facts were used, and where they come from, add `--describe`:

```text
> any --describe population finland / population world
0.000692213478206…
# Description of constants used (--describe):
"population world" => Population of World in 2023 (Population data from the UN) <https://population.un.org/wpp/>
"population finland" => Population of Finland in 2023 (Population data from the UN) <https://population.un.org/wpp/>
```

This is worth doing when you ask for something new, since a fact that isn't in
the database gives you whatever is closest to it:

```text
> any --describe mass sun
8.929647544390…e22 kg
# Description of constants used (--describe):
"mass sun" => Mass of the satellite Io (NASA factsheet about planets and satellites) <https://github.com/devstronomy/nasa-data-scraper>
```

## Years

Populations are known for every year from 1950 to 2023. Name the year to get
one, or leave it out for the latest:

```text
> any population world 1950
2493092874

> any population world / population world 1950
3.245661259709…
```

## Words that mean something else

A fact is looked up from the words and numbers that follow each other in an
expression, up to the next operator. Some names have an operator in them, like
the `-` in Guinea-Bissau, and `to` can't be part of a fact since it
[converts](units.md#converting). Put the words in curly braces to look up
exactly them:

```text
> any population guinea-bissau
12252129

> any {population guinea-bissau}
2153365
```

Writing the name with a space instead, as in `population guinea bissau`, works
too.

## What there is

These are the facts in the database, and where they come from:

* The population of every country, region and area of the world, for each year
  from 1950 to 2023, from the [World Population Prospects
  2024](https://population.un.org/wpp/) of the United Nations. Ask for
  `population <name>` or `population <name> <year>`.
* The mass, radius, diameter, orbital distance, orbital period and length of a
  solar day of the planets, and the mass, radius and diameter of their moons,
  from [NASA's planetary fact
  sheets](https://nssdc.gsfc.nasa.gov/planetary/factsheet/) as collected by
  [nasa-data-scraper](https://github.com/devstronomy/nasa-data-scraper). Ask
  for things like `mars radius`, `jupiter orbital period` or `titan mass`.
* The mathematical constants `pi` (`π`), `tau` (`τ`) and `e`.
* The physical constants `c` (the speed of light), `G` (the gravitational
  constant) and `g0` (standard gravity).
* A few distances, such as `distance london new york` and `observable universe
  size`.

The facts are built into `any`, and new releases come with the latest data.
[Working on anything](contributing.md) describes how to update them, and how to
add facts of your own.
