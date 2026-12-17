# Installing anything

anything is a single program, `any`, with everything that it knows built in.

Prebuilt binaries are published for x86\_64 Linux, aarch64 macOS and x86\_64
Windows on every [release](https://github.com/udoprog/anything/releases), along
with `.rpm` and `.deb` packages for x86\_64 Linux.

## With the install script

```sh
curl -fsSL https://udoprog.github.io/anything/install.sh | sh
```

It downloads the latest release for your platform and installs `any` into
`~/.local/bin`. Two environment variables change what it does:

* `ANYTHING_INSTALL_DIR` installs somewhere else, such as
  `ANYTHING_INSTALL_DIR=~/bin`.
* `ANYTHING_VERSION` installs a specific release instead of the latest one.

If the directory isn't in your `PATH`, add it to your shell profile:

```sh
export PATH="$HOME/.local/bin:$PATH"
```

## On Windows

Download `anything-<version>-x86_64-windows.zip` from the latest
[release](https://github.com/udoprog/anything/releases), and put the `any.exe`
in it in a directory that is in your `PATH`.

## With a package

Every release has an `.rpm` and a `.deb` for x86\_64 Linux. Download the one for
your system from the [releases](https://github.com/udoprog/anything/releases),
and install it with `dnf install ./anything-*.rpm` or `apt install
./anything-*.deb`.

## With Cargo

With a recent Rust toolchain:

```sh
cargo install --locked anything
```

This is also how to install it on platforms without a prebuilt binary.

## Updating

```sh
any --self-update
```

This replaces the running `any` with the latest release, if there is a newer
one. Add `--force` to install the latest release even if it is the one you
have. If `any` was installed by a package manager, update it with that instead.

New releases come with updated facts. The first time that a new `any` runs it
rebuilds its search index, which is kept in your data directory, such as
`~/.local/share/facts` on Linux. This takes a moment, and only happens once.

## Next

Now for the fun part:

```sh
any 1 mile to km
```

* [Calculating](calculating.md) is a tour of what you can ask.
