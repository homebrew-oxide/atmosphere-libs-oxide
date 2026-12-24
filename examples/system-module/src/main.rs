// SPDX-License-Identifier: GPL-2.0-only

//! A system module with a service of its own, `greeter`.
//!
//! When it starts, it writes `greeter.log` to the SD card. The service adds two numbers and hands out
//! the text of `config/greeter.txt`.

#![cfg_attr(target_os = "horizon", no_std, no_main)]

use ams_fs::{CreateOption, File, OpenMode, ReadOption, WriteOption};
use ams_mem::StaticHeap;
use ams_os::expect_success;
use ams_results::fs;
use ams_runtime::{SystemModule, system_module};
use ams_sf::{MapAlias, Object, OutBuffer, Result, ServerManager, interface};
use ams_sm::{ServiceManager, ServiceName};

const NAME: ServiceName = ServiceName::new("greeter");
/// How many clients can use the service at the same time.
const SESSIONS: usize = 4;

/// The client for files needs a small heap.
#[cfg_attr(target_os = "horizon", global_allocator)]
static _HEAP: StaticHeap<0x1_0000> = StaticHeap::new();

interface! {
    trait IGreeter(0x4752_4545) => GreeterClient {
        [0] fn add(&self, left: u32, right: u32) -> Result<u32>;
        /// Returns the size of the text.
        [1] fn text(&self, buffer: OutBuffer<'_, MapAlias>) -> Result<u32>;
    }
}

struct Greeter;

impl IGreeter for Greeter {
    fn add(&self, left: u32, right: u32) -> Result<u32> {
        Ok(left.wrapping_add(right))
    }

    fn text(&self, mut buffer: OutBuffer<'_, MapAlias>) -> Result<u32> {
        let file = ams_fs_client::open_file("sdmc:/config/greeter.txt", OpenMode::READ)?;
        let mut text = [0; 0x100];
        let size = file.read(0, &mut text, ReadOption::empty())?;
        Ok(buffer.copy_from(&text[..size]) as u32)
    }
}

static GREETER: Greeter = Greeter;
/// One port, for the one service.
static SERVER: ServerManager<1, SESSIONS> = ServerManager::new();

fn write_log(text: &[u8]) -> Result {
    let path = "sdmc:/greeter.log";
    match ams_fs_client::create_file(path, 0, CreateOption::empty()) {
        Ok(()) | Err(fs::PATH_ALREADY_EXISTS) => {}
        Err(error) => return Err(error),
    }
    let file = ams_fs_client::open_file(path, OpenMode::WRITE | OpenMode::ALLOW_APPEND)?;
    file.write(0, text, WriteOption::FLUSH)
}

struct Module;

impl SystemModule for Module {
    fn initialize() {
        ams_fs_client::initialize_for_system();
        // Errors of files come back as results and do not end the program.
        ams_fs_client::set_enabled_auto_abort(false);
        expect_success(ams_fs_client::mount_sd_card("sdmc"));
    }

    fn main() {
        expect_success(write_log(b"greeter runs\n"));

        let services = expect_success(ServiceManager::open());
        let port = expect_success(services.register_service(NAME, SESSIONS as u32, false));
        SERVER.register_object(port, Object::<dyn IGreeter>::from_static(&GREETER));
        SERVER.run();
    }
}

system_module!(Module, name = "system-module");
