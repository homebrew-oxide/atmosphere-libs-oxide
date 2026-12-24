# Crates

This page lists every crate, for people who look for a part of the libraries. The last column has the C++ namespace with the same job in Atmosphere-libs.

`cargo doc --open -p <crate>` shows the documentation of a crate.

## Programs and services

What every module needs.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-runtime`](../crates/ams-runtime) | Startup, crash reports and diagnostics for system modules | `ams::init`, `ams::hos` |
| [`ams-os`](../crates/ams-os) | Threads, locks, events and memory for system modules | `ams::os` |
| [`ams-mem`](../crates/ams-mem) | Allocators for system modules | `ams::mem` |
| [`ams-sf`](../crates/ams-sf) | Interfaces, servers and clients for inter-process communication | `ams::sf`, `ams::tipc` |
| [`ams-sm`](../crates/ams-sm) | Client of the service manager | `ams::sm` |
| [`ams-mitm`](../crates/ams-mitm) | Servers between a service and its clients | `ams::mitm` |
| [`ams-results`](../crates/ams-results) | Result codes shared by every Atmosphere component | None |
| [`ams-util`](../crates/ams-util) | Containers, bit fields and small helpers that core does not have | `ams::util` |
| [`ams-diag`](../crates/ams-diag) | Logs and observers of system modules | `ams::diag` |
| [`ams-svc-user`](../crates/ams-svc-user) | Supervisor calls from user mode, with a simulated kernel for host tests | `ams::svc` |
| [`ams-svc`](../crates/ams-svc) | Supervisor calls of the Horizon kernel: numbers, types and calling convention | `ams::svc` |
| [`ams-common`](../crates/ams-common) | Versions of the release, the system and its file system process, and the crash report layout | `ams::hos` |
| [`ams-lmem`](../crates/ams-lmem) | Small heaps on memory of the caller | `ams::lmem` |

## Files and contents

The file system service, and the formats and stores behind it.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-fs-client`](../crates/ams-fs-client) | Files and file systems of the file system service | `ams::fs` |
| [`ams-fs`](../crates/ams-fs) | Paths, storages and file systems | `ams::fs` |
| [`ams-fs-atmosphere`](../crates/ams-fs-atmosphere) | Files on the SD card that replace files of the system | `ams::fs` |
| [`ams-fssrv-sf`](../crates/ams-fssrv-sf) | Interfaces of the file system services | `ams::fssrv::sf` |
| [`ams-fssrv-adapters`](../crates/ams-fssrv-adapters) | Service objects for file systems and storages | `ams::fssrv::impl` |
| [`ams-fssrv`](../crates/ams-fssrv) | The server for file systems, and what programs may do with it | `ams::fssrv` |
| [`ams-fssystem`](../crates/ams-fssystem) | Storages of content archives, and the buffers behind them | `ams::fssystem` |
| [`ams-fssystem-fs`](../crates/ams-fssystem-fs) | File systems in images and on top of other file systems | `ams::fssystem` |
| [`ams-ncm-types`](../crates/ams-ncm-types) | IDs of programs, contents and storages | `ams::ncm` |
| [`ams-ncm`](../crates/ams-ncm) | Contents of programs: interfaces, clients and server of the content manager, and tasks that install | `ams::ncm` |
| [`ams-lr`](../crates/ams-lr) | The location resolver, which knows the paths of programs and data | `ams::lr` |
| [`ams-kvdb`](../crates/ams-kvdb) | Stores for keys and values in files and in memory | `ams::kvdb` |
| [`ams-gc`](../crates/ams-gc) | Headers, certificates and keys of game cards | `ams::gc` |
| [`ams-fat`](../crates/ams-fat) | FAT12, FAT16, FAT32 and exFAT file systems without allocation | `ams::fat` |
| [`ams-nim`](../crates/ams-nim) | Tasks of the service that installs contents from the network | `ams::nim` |

## Services of Atmosphere and the system

Types and clients, and for some the parts of the server.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-pm`](../crates/ams-pm) | Types, interfaces and clients of the process manager | `ams::pm` |
| [`ams-ldr`](../crates/ams-ldr) | Types, interfaces and clients of the loader | `ams::ldr` |
| [`ams-ro`](../crates/ams-ro) | Types, interfaces and clients of the service for relocatable objects | `ams::ro` |
| [`ams-pgl`](../crates/ams-pgl) | Types, interfaces and client of the program launcher | `ams::pgl` |
| [`ams-boot2`](../crates/ams-boot2) | The order in which the programs of the system start | `ams::boot2` |
| [`ams-settings`](../crates/ams-settings) | Settings of the system and facts from the factory | `ams::settings` |
| [`ams-settings-store`](../crates/ams-settings-store) | Store of the settings for developers | `ams::settings` |
| [`ams-spl`](../crates/ams-spl) | Interfaces and client of the secure platform services, and the calls to the secure monitor | `ams::spl` |
| [`ams-smc`](../crates/ams-smc) | Numbers and results of the calls to the secure monitor | `ams::spl::smc` |
| [`ams-time`](../crates/ams-time) | Dates and the clocks of the console | `ams::time` |
| [`ams-hid`](../crates/ams-hid) | Client that reads the buttons of the controllers | `ams::hid` |
| [`ams-psc`](../crates/ams-psc) | Client of the service that puts the console to sleep | `ams::psc` |
| [`ams-fatal`](../crates/ams-fatal) | Types and interfaces of the service that shows crashes | `ams::fatal` |
| [`ams-err`](../crates/ams-err) | What errors carry for the screen that shows them | `ams::err` |
| [`ams-erpt`](../crates/ams-erpt) | Error reports of the system | `ams::erpt` |
| [`ams-sprofile`](../crates/ams-sprofile) | Profiles that change how the services of the system work | `ams::sprofile` |
| [`ams-capsrv`](../crates/ams-capsrv) | Screenshots and the decoder for their files | `ams::capsrv` |
| [`ams-nsd`](../crates/ams-nsd) | The environment of Nintendo's servers that a console uses | `ams::nsd` |
| [`ams-updater`](../crates/ams-updater) | Checks and updates the boot images in the built-in storage | `ams::updater` |
| [`ams-dmnt`](../crates/ams-dmnt) | Types, interface and client of the cheat service | `ams::dmnt` |
| [`ams-osdbg`](../crates/ams-osdbg) | What a debugger can tell about the threads of another program | `ams::osdbg` |
| [`ams-lm`](../crates/ams-lm) | Logs of all programs, for the SD card and for a computer | `ams::lm` |
| [`ams-emummc-api`](../crates/ams-emummc-api) | Tells whether the eMMC is redirected to the SD card, and where to | `ams::emummc` |

## Configuration and patches

What Atmosphere reads from the SD card.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-cfg`](../crates/ams-cfg) | Configuration on the SD card: flags of programs and what replaces them | `ams::cfg` |
| [`ams-cfg-console`](../crates/ams-cfg-console) | What the configuration on the SD card needs from the services of the system | `ams::cfg` |
| [`ams-ini`](../crates/ams-ini) | Parser for configuration files with sections | `ams::util::ini` |
| [`ams-patcher`](../crates/ams-patcher) | Patches from the SD card for the code of modules | `ams::patcher` |

## Devices

Drivers, and the services that share them.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-reg`](../crates/ams-reg) | Typed device registers and volatile access to them | `ams::reg` |
| [`ams-tegra`](../crates/ams-tegra) | Registers of the Tegra X1 | None |
| [`ams-dd`](../crates/ams-dd) | Data cache maintenance and register mappings for device drivers | `ams::dd` |
| [`ams-dd-user`](../crates/ams-dd-user) | Device registers and device address spaces for system modules | `ams::dd` |
| [`ams-ddsf`](../crates/ams-ddsf) | Devices, sessions and event loops that all device drivers share | `ams::ddsf` |
| [`ams-gpio`](../crates/ams-gpio) | Driver, client and service for the general purpose pins of the console | `ams::gpio` |
| [`ams-i2c`](../crates/ams-i2c) | Driver, client and service for the I2C buses of the console | `ams::i2c` |
| [`ams-pwm`](../crates/ams-pwm) | Driver, client and service for the pulse width modulation of the console | `ams::pwm` |
| [`ams-pinmux`](../crates/ams-pinmux) | Driver for the functions and electrical state of the pads of the console | `ams::pinmux` |
| [`ams-pcv`](../crates/ams-pcv) | What device drivers need from the control of clocks, resets and voltages | `ams::pcv` |
| [`ams-powctl`](../crates/ams-powctl) | Drivers for the battery and the charger of the console | `ams::powctl` |
| [`ams-wec`](../crates/ams-wec) | The events that wake the console from sleep | `ams::wec` |
| [`ams-cal`](../crates/ams-cal) | Calibration data of the battery | `ams::cal` |
| [`ams-sdmmc`](../crates/ams-sdmmc) | Driver for the SD card, the eMMC and the game card controller | `ams::sdmmc` |
| [`ams-usb`](../crates/ams-usb) | USB with the console as the device | `ams::usb` |

## Network and development computers

Sockets, and the connection to a computer that runs development tools.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-socket`](../crates/ams-socket) | Network sockets over the service bsd | `ams::socket` |
| [`ams-host-socket`](../crates/ams-host-socket) | Connections from programs on a computer to system modules | None |
| [`ams-htclow`](../crates/ams-htclow) | Channels between the console and a computer over USB or the network | `ams::htclow` |
| [`ams-htc`](../crates/ams-htc) | Calls to a development computer, its variables and the state of the connection | `ams::htc` |
| [`ams-htc-server`](../crates/ams-htc-server) | Server of the service for a development computer, and its preparation for sleep | `ams::htc::server` |
| [`ams-htc-tenv`](../crates/ams-htc-tenv) | The service for variables of programs that a development computer starts | `ams::htc::tenv` |
| [`ams-htcs`](../crates/ams-htcs) | Sockets on a development computer | `ams::htcs` |
| [`ams-htcs-server`](../crates/ams-htcs-server) | Server of the service for sockets on a development computer | `ams::htcs::impl` |
| [`ams-htcfs`](../crates/ams-htcfs) | Files of a development computer, their service and a file system | `ams::htcfs` |
| [`ams-tma`](../crates/ams-tma) | Interfaces of the services that reach programs, files and variables of a computer | `ams::tma` |
| [`ams-cs`](../crates/ams-cs) | Commands for a console that is connected to a computer | `ams::cs` |
| [`ams-scs`](../crates/ams-scs) | Commands from programs on a computer | `ams::scs` |

## Ciphers and compression

Pure code without a console.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-crypto`](../crates/ams-crypto) | Ciphers, hashes and RSA in safe Rust | `ams::crypto` |
| [`ams-crypto-arm64`](../crates/ams-crypto-arm64) | AES, SHA-1 and SHA-256 with the ARMv8 cryptography instructions | `ams::crypto` |
| [`ams-compression`](../crates/ams-compression) | LZ4 and Zstandard without allocation | `ams::util` |
| [`ams-jpeg`](../crates/ams-jpeg) | Decodes and encodes baseline JPEG files, one row at a time | None |

## Tools and tests

For your computer. The mocks stand in for the console in tests.

| Crate | What it is for | In C++ |
|---|---|---|
| [`ams-pack`](../crates/ams-pack) | Packs programs into the files that the console loads, on the host | None |
| [`ams-pack-mock`](../crates/ams-pack-mock) | Made-up programs for the tests of the file formats | None |
| [`ams-exo-mock`](../crates/ams-exo-mock) | Recording register blocks for the tests of drivers | None |
| [`ams-sm-mock`](../crates/ams-sm-mock) | A service manager for tests of servers | None |
| [`ams-fs-mock`](../crates/ams-fs-mock) | File system in memory for tests | None |
| [`ams-fat-mock`](../crates/ams-fat-mock) | Volumes in memory for tests, and a check of them | None |
| [`ams-fssystem-mock`](../crates/ams-fssystem-mock) | Archives for tests, with keys that only exist there | None |
| [`ams-ncm-mock`](../crates/ams-ncm-mock) | Storages, content metas and other services for tests of the content manager | None |
| [`ams-htclow-mock`](../crates/ams-htclow-mock) | Development computer at the other end of a connection, for tests | None |
| [`ams-crypto-vectors`](../crates/ams-crypto-vectors) | Expected values for the tests of ciphers, hashes and signatures | None |

## Related

- [Write a system module](system-module.md)
- [Write a mitm module](mitm-module.md)
