# Write a system module

This page takes you from nothing to a system module of your own: a program without a screen that the console starts with the system. You need a computer with git, and a console with Atmosphere to run the result.

## Install the tools

1. Install [rustup](https://rustup.rs/).
2. Install `ams-pack`, which makes the file that the console loads:

   ```sh
   cargo install --locked --git https://github.com/homebrew-oxide/atmosphere-libs-oxide --features cli ams-pack
   ```

You do not need devkitPro. Rust links the module with its own linker.

## Build the example

1. Copy the example into a folder of its own:

   ```sh
   git clone https://github.com/homebrew-oxide/atmosphere-libs-oxide
   cp -r atmosphere-libs-oxide/examples/system-module my-module
   cd my-module
   ```

2. Build and pack it:

   ```sh
   cargo pack
   ```

The first build downloads the Rust toolchain that `rust-toolchain.toml` names. The result is `exefs.nsp`.

## Run it on the console

1. Turn the console off and put its SD card into your computer.
2. Create the folder of the module, named after its program ID, and an empty file `boot2.flag`. The flag starts the module with the system:

   ```text
   atmosphere/
     contents/
       420000000000e001/
         exefs.nsp
         flags/
           boot2.flag
   ```

3. Put the card back and start the console.

The module writes `greeter.log` to the root of the SD card. When the file is not there, see [Find out why a module does not run](troubleshooting.md).

## What the example does

`src/main.rs` has these parts:

| Part | What it is for |
|---|---|
| `#[global_allocator]` | The heap. It is part of the module, so its size counts even when it is empty |
| `interface!` | The commands of the service, with their numbers and types. It makes a trait for the server and a client |
| `impl IGreeter for Greeter` | What the commands do |
| `ServerManager<1, SESSIONS>` | Receives requests for one service with up to `SESSIONS` clients |
| `SystemModule::initialize` | Runs first. Open the services here that the module needs |
| `SystemModule::main` | Runs next. The module ends when it returns |
| `system_module!` | Names the type that the startup code calls |

Another module uses the service like this:

```rust
let services = ServiceManager::open()?;
let session = services.get_service(ServiceName::new("greeter"))?;
let greeter = GreeterClient::from(Session::new(session)?);
let sum = greeter.add(40, 2)?;
```

A program in C reaches it with `smGetService(&service, "greeter")` and `serviceDispatchInOut(&service, 0, in, out)` of libnx.

## Make it yours

Change these before you give the module to anybody:

1. The program ID in `system-module.json`, in all three lines. Take a number that no other module has. The folder on the SD card has the same name.
2. The name in `Cargo.toml`, in `system_module!` and in the first line of the JSON.
3. The name of the service, in `src/main.rs` and in `service_host`.
4. The name of the JSON file, and with it the `pack` line in `.cargo/config.toml`.

## Permissions

The JSON file says what the module may do. The console enforces it.

| Field | Contents |
|---|---|
| `service_access` | Names of the services that the module opens |
| `service_host` | Names of the services that it registers |
| `filesystem_access` | Rights for files and partitions, as bits. The example has all of them |
| `syscalls` | Calls to the kernel. `cargo pack` prints a warning with the lines that are missing |
| `main_thread_stack_size` | The stack of the main thread, a multiple of `0x1000` |
| `pool_partition` | The part of the memory that the module takes. `2` is the one for system modules |

## Memory

All system modules share a few megabytes. When they run out, programs of the system do not start, and with them the console. Keep heaps, stacks and buffers small. `ams-mem` has the allocators:

- `StaticHeap<SIZE>` has a fixed size and is a good default.
- `NoHeap` is for modules that never allocate.
- `StandardAllocator` takes memory that you give it.

## Test on your computer

The libraries also build for your computer, where they simulate the kernel. `cargo test` runs your own tests there without a console.

## Next steps

- [Write a mitm module](mitm-module.md)
- [Crates](crates.md)
