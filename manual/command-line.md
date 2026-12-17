# The command line

```text
any [OPTIONS] [QUERY]...
```

Everything that isn't an option is the query, and the words of it are put
together with spaces in between. So `any 1 mile to km` and `any '1 mile to km'`
are the same.

## Options

| Option | What it does |
|--------|--------------|
| `--describe` | Says which [facts](facts.md) were used, and where they come from. |
| `--exact` | Shows the answer as an exact fraction instead of in decimals. |
| `--syntax` | Shows how the query was read, as a syntax tree. |
| `--self-update` | Replaces `any` with the latest release, if there is a newer one, and does nothing else. |
| `--force` | With `--self-update`, installs the latest release even if it is the one you have. |
| `-h`, `--help` | Shows a summary of the options. |
| `-V`, `--version` | Shows the version of `any`. |

Options can go before or after the query. Anything after `--` is part of the
query, even if it looks like an option.

## Quoting

Your shell reads the command line before `any` gets to see it, and some of the
characters that anything uses mean something to the shell too:

* `*` is a pattern for file names, and can be replaced with the files in the
  current directory.
* `(` and `)` group commands, or start a pattern.
* `^`, `%`, `{` and `}` mean something in some shells, such as `^` in zsh.

To be safe, put a query that uses any of them in single quotes:

```sh
any '(2 + 3) * 4'
any '75 kg * standard gravity to N'
```

A query that is only words, numbers, `+`, `-`, `/` and `to` is fine without
them:

```sh
any population finland / population world
```

## Negative numbers

A query can start with a negative number. `-` followed by something else than a
second `-` is taken to be part of the query, so these work like you would
expect:

```text
> any -40 °C to °F
-40 °F

> any -5 + 3
-2
```

A minus sign belongs to the number that it is written in front of, so it can't
be used on a fact or on parentheses. Write `-1 * pi` instead of `-pi`.

## When things go wrong

When the query has an error in it, `any` points it out and exits with a status
that isn't zero, as it does for other errors such as an option that it doesn't
know. So you can tell from a script whether it worked:

```sh
if share=$(any population finland / population world); then
    echo "Finland is $share of the world"
fi
```

Logging is printed to standard error, and can be turned on with the `RUST_LOG`
environment variable, such as `RUST_LOG=debug any 1 + 1`.
