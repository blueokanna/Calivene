#![no_std]
#![no_main]

use calivene::tzcraft::{Duration, FractionDigits};
use calivene::wire::TimeUnit;
use core::hint::{black_box, spin_loop};
use core::panic::PanicInfo;

// Link-only fixture. Keeping the conversions live forces the final image to
// resolve their symbols even without an allocator or the standard library.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let unit = TimeUnit::Microseconds;
    let ticks = unit.decode_ticks(black_box(-1_000_001)).unwrap();
    let ticks = ticks.checked_add(Duration::microseconds(1)).unwrap();
    let mut output = [0; 40];
    let len = ticks
        .write_rfc3339(&mut output, FractionDigits::Micro)
        .unwrap();
    assert_eq!(black_box(&output[..len]), b"1969-12-31T23:59:59.000000Z");
    halt()
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    halt()
}

fn halt() -> ! {
    loop {
        spin_loop();
    }
}
