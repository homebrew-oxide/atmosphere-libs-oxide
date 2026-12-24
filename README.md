# atmosphere-libs-oxide

[![Sponsor](https://img.shields.io/badge/Sponsor-DevYukine-EA4AAA?logo=githubsponsors&logoColor=white)](https://github.com/sponsors/DevYukine)

atmosphere-libs-oxide is a set of libraries for Nintendo Switch system modules, a Rust rewrite of [Atmosphere-libs](https://github.com/Atmosphere-NX/Atmosphere-libs) and not a binding to it.

[Features](#supported-features) · [Install](#install) · [Quick start](#quick-start) · [Documentation](#documentation)

## Supported features

| Area | What is there |
|---|---|
| System modules | Startup, crash reports, threads, locks, events, shared memory, small heaps |
| Services | Servers and clients for inter-process communication, one typed client for each service of Atmosphere |
| Mitm modules | Servers between a service of the system and its clients |
| Files | SD card, save data, content archives, FAT and exFAT |
| Devices | GPIO, I2C, PWM, power, SD card and eMMC, USB, buttons |
| Network | Sockets, and the connection to a development computer |
| Data | Ciphers, hashes, signatures, LZ4, Zstandard, JPEG, INI |
| Packing | `ams-pack` makes NSP, NSO, NPDM and KIP files on your computer |

The libraries are `no_std`. The Rust standard library is not available on the console.

## Install

For a first module you need git, [rustup](https://rustup.rs/), the packing tool below, and a console with Atmosphere. devkitPro is not needed.

```sh
# The packing tool, into ~/.cargo/bin
cargo install --locked --git https://github.com/homebrew-oxide/atmosphere-libs-oxide --features cli ams-pack
```

The crates are not on crates.io. A module takes them from GitHub:

```toml
[dependencies]
ams-runtime = { git = "https://github.com/homebrew-oxide/atmosphere-libs-oxide" }
```

## Quick start

Copy an example and pack it:

```sh
git clone https://github.com/homebrew-oxide/atmosphere-libs-oxide
cp -r atmosphere-libs-oxide/examples/system-module my-module
cd my-module

# Build the module and pack it as exefs.nsp
cargo pack
```

Put `exefs.nsp` into the folder `atmosphere/contents/420000000000e001` on the SD card, and next to it an empty file `flags/boot2.flag`, which starts the module with the console.

[Write a system module](docs/system-module.md) explains each step and what to change for a module of your own.

The modules run on [atmosphere-oxide](https://github.com/homebrew-oxide/atmosphere-oxide) and on the original Atmosphere. Both were tested in a virtual machine and not on a console.

## Documentation

| Guide | Contents |
|---|---|
| [Docs index](docs/README.md) | Every page |
| [Write a system module](docs/system-module.md) | From nothing to a module with a service of its own |
| [Write a mitm module](docs/mitm-module.md) | A server between a service of the system and its clients |
| [Find out why a module does not run](docs/troubleshooting.md) | Crash reports and error codes |
| [Crates](docs/crates.md) | Every crate, and its counterpart in the C++ libraries |

## Development

```sh
cargo test
```

The tests run on your computer. `cargo build-switch` builds all crates for the console. The examples are a workspace of their own in `examples`, which uses the crates of the same clone.

## Contributing

Issues are welcome, and so are changes with a test. Run `cargo test` first. Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/).

## License

[GPL-2.0-only](LICENSE), the license of Atmosphere. A program that you build with these libraries has to be under GPL-2.0 as well when you give it to others. [NOTICE](NOTICE) names the upstream version. `ams-jpeg` has its own license file.

## Acknowledgments

The design and behavior come from [Atmosphere](https://github.com/Atmosphere-NX/Atmosphere) by SciresM, TuxSH, hexkyz, fincs and its contributors.
