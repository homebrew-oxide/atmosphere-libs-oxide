# Write a mitm module

This page is for people who want to change what a service of the system tells its clients. A mitm module is a system module that sits between the two. The example makes the home menu show half of the battery charge.

[Write a system module](system-module.md) explains the parts that both kinds share.

## Build the example

1. [Install the tools](system-module.md#install-the-tools).
2. Copy the example into a folder of its own:

   ```sh
   git clone https://github.com/homebrew-oxide/atmosphere-libs-oxide
   cp -r atmosphere-libs-oxide/examples/mitm-module my-mitm
   cd my-mitm
   ```

3. Build and pack it:

   ```sh
   cargo pack
   ```

The result is `exefs.nsp`.

## Run it on the console

1. Turn the console off and put its SD card into your computer.
2. Create these files. `boot2.flag` is empty:

   ```text
   atmosphere/
     contents/
       420000000000e002/
         exefs.nsp
         flags/
           boot2.flag
   ```

3. Put the card back and start the console. The home menu shows half of the charge.

When the console does not start, delete the folder again and see [Find out why a module does not run](troubleshooting.md).

## How the module works

1. `ams_mitm::install_mitm` tells the service manager that the module wants the clients of `psm`.
2. For each new client, the service manager asks `is_wanted`. A client that is not wanted gets the real service.
3. For a wanted client, `accept` runs. `ams_mitm::acknowledge` returns the client and a session with the real service, and the module makes an object that answers the client.
4. A command in `mitm_interface!` calls the function of that object. Every other command goes to the real service without a change.

A function can also hand a single request on. It returns `SHOULD_FORWARD_TO_SESSION` from `ams_results::sm::mitm`.

## Change another service

1. Look up the commands of the service, with their numbers and types, for example on [switchbrew](https://switchbrew.org/wiki/Services_API).
2. Put the commands that you change into `mitm_interface!`, and nothing else.
3. Put the name of the service into `NAME`, and into `service_host` and `service_access` of the JSON file.
4. Set the limits of the server, `SESSIONS` and `POINTER_BUFFER`. The table below says how.
5. Decide in `is_wanted` who gets the module. The programs that start the console need some services before the module runs, so leave them out.
6. Change the program ID and the names as in [Make it yours](system-module.md#make-it-yours).

| Limit | What to choose |
|---|---|
| `SESSIONS` | More than the clients that use the service at the same time. One client too many ends the module with error `2011-0102` |
| `POINTER_BUFFER` | At least the size that the real service has. When it is too small, the first client ends the module with error `2011-0141` |

> [!WARNING]
> Do not go between the console and its battery charger, clocks or storage without a reason. A mistake there can damage data or the console.

## Next steps

- [Find out why a module does not run](troubleshooting.md)
- [Crates](crates.md)
