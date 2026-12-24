// SPDX-License-Identifier: GPL-2.0-only

//! A server between `psm`, the service for the battery, and its clients.
//!
//! The home menu and all programs that start after it see half of the charge. Every other command goes
//! to the real service.

#![cfg_attr(target_os = "horizon", no_std, no_main)]

use ams_mem::NoHeap;
use ams_os::expect_success;
use ams_results::sf;
use ams_runtime::{SystemModule, system_module};
use ams_sf::{
    AnyObject, Cmif, ForwardSession, Object, ObjectPool, Result, ServerManager, mitm_interface,
};
use ams_sm::{MitmProcessInfo, ServiceName};

const NAME: ServiceName = ServiceName::new("psm");
/// How many clients can use the service at the same time.
const SESSIONS: usize = 16;
/// The size of the buffer for small arguments, at least that of the real service.
const POINTER_BUFFER: usize = 0x1000;

/// Nothing here allocates.
#[cfg_attr(target_os = "horizon", global_allocator)]
static _HEAP: NoHeap = NoHeap;

mitm_interface! {
    /// Only the commands that change.
    trait IBattery(0x4241_5454) => BatteryClient {
        [0] fn charge_percentage(&self) -> Result<u32>;
    }
}

struct Battery {
    service: Object<ForwardSession>,
}

impl IBattery for Battery {
    fn charge_percentage(&self) -> Result<u32> {
        let charge = BatteryClient::from(self.service.clone()).charge_percentage()?;
        Ok(charge / 2)
    }
}

/// One port, for the one service.
static SERVER: ServerManager<1, SESSIONS, POINTER_BUFFER> = ServerManager::new();
static SERVICES: ObjectPool<ForwardSession, SESSIONS> = ObjectPool::new();
static BATTERIES: ObjectPool<Battery, SESSIONS> = ObjectPool::new();

/// Whether a client gets this server. The programs of the system before the home menu do not, because
/// they start and stop the console.
fn is_wanted(client: &MitmProcessInfo) -> bool {
    client.program_id >= 0x0100_0000_0000_1000
}

/// Runs for every new client.
fn accept() -> Result<(AnyObject<Cmif>, Object<ForwardSession>)> {
    let (_, service) = ams_mitm::acknowledge(NAME, &SERVICES)?;
    let battery: Object<dyn IBattery> = BATTERIES
        .insert(Battery {
            service: service.clone(),
        })
        .ok_or(sf::hipc::OUT_OF_SESSION_MEMORY)?;
    Ok((battery.into(), service))
}

struct Module;

impl SystemModule for Module {
    fn main() {
        let port = expect_success(ams_mitm::install_mitm(NAME, is_wanted));
        SERVER.register_mitm(port, accept);
        SERVER.run();
    }
}

system_module!(Module, name = "mitm-module");
