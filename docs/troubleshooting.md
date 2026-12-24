# Find out why a module does not run

This page is for people whose module does not start, or takes the console down with it. Check the warnings of the packing tool first, then the crash report.

## Warnings of the packing tool

`cargo pack` compares the module with its JSON file. A warning does not stop it.

| Warning | What to do |
|---|---|
| The program contains system calls that the description does not allow | Add the lines that it prints to `syscalls`. Leave a call out only when you know that the module never makes it |
| The program has no stack | Set `main_thread_stack_size` to at least `0x1000` |

A description without services is an error, because the console does not start such a module. Name one in `service_access`, for example `fatal:u`.

## The module does not start

When the console starts and nothing happens, check these:

- The folder below `atmosphere/contents` has the program ID of the JSON file, with all 16 digits.
- `flags/boot2.flag` is there. Some systems hide file extensions, and the file is `boot2.flag.txt`.
- No other module has the same program ID.
- Every service that the module opens exists. The service manager lets a module wait until somebody registers the service.

## Read a crash report

A crash of a module restarts the console, which then shows the program ID and the kind of the error. The report is in `atmosphere/fatal_errors` on the SD card. These commands print the two values that say most:

```sh
# x0, the error of a program that ended itself
od -A n -t x4 -j 0x10 -N 4 report_<number>.bin

# The state of the processor, for the other kinds
od -A n -t x4 -j 0x12c -N 4 report_<number>.bin
```

Replace `<number>` with the number that the console shows.

| Error on the screen | What it means |
|---|---|
| `std::abort() called` | The module ended itself, because of a panic or in `expect_success`. The error is in `x0` |
| `Bad SVC` | The JSON file lacks a system call. The last two digits of the second value are its number |
| `Data Abort`, `Instruction Abort` | Access to memory that is not there. A stack that is too small does this as well |

## Error codes

`x0` has the module and the description of the error in one number. Split it like this, here for `0x1003`:

- The module is `2000` plus the lower 9 bits: `2003`.
- The description is the rest, `0x1003 >> 9`: `0008`.

These errors are common in new modules:

| Error | `x0` | Cause |
|---|---|---|
| `2003-0008` | `0x1003` | An allocation failed. Make the heap larger |
| `2011-0102` | `0xcc0b` | More clients than `SESSIONS` at the same time |
| `2011-0141` | `0x11a0b` | `POINTER_BUFFER` is smaller than that of the real service |
| `2021-0004` | `0x815` | Another program has registered the service |
| `2021-0006` | `0xc15` | The name of the service is not valid |
| `2021-0008` | `0x1015` | The service is not in `service_access` or `service_host` |

The names of all errors are in the crate `ams-results`.

## Related

- [Write a system module](system-module.md)
- [Write a mitm module](mitm-module.md)
