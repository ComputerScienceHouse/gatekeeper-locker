use gpio_cdev::{Chip, LineHandle, LineRequestFlags};
use std::path::Path;
use std::thread;
use std::time::Duration;

pub trait Locker: Send {
    /// Unlock the locker
    fn unlock(&self);
}

#[derive(Default, Debug)]
pub struct FakeLocker;

impl Locker for FakeLocker {
    fn unlock(&self) {
        println!("Simulating unlocking locker...");
    }
}

#[derive(Debug)]
pub struct ZuulLocker {
    relay: LineHandle,
}

impl ZuulLocker {
    pub fn new<P: AsRef<Path>>(gpio_dev_path: &P, relay_pin: u32) -> Self {
        let mut chip = Chip::new(gpio_dev_path).expect("Bad GPIO path");
        let relay = chip
            .get_line(relay_pin)
            .and_then(|line| line.request(LineRequestFlags::OUTPUT, 0, "locker-relay"))
            .expect("Bad locker relay pin");

        Self { relay }
    }
}

impl Locker for ZuulLocker {
    fn unlock(&self) {
        self.relay.set_value(1).expect("Couldn't activate relay");
        thread::sleep(Duration::from_millis(500));
        self.relay.set_value(0).expect("Couldn't deactivate relay");
    }
}
