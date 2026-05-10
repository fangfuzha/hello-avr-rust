#![no_std]
#![no_main]

use panic_halt as _;
use ufmt::uwriteln;

#[arduino_hal::entry]
fn main() -> ! {
    // 获取 AVR 外设的所有权
    let dp = arduino_hal::Peripherals::take().unwrap();
    // Arduino Uno 的引脚定义在 `arduino_hal::pins!` 宏中，其他板子可能有不同的引脚定义
    let pins = arduino_hal::pins!(dp);
    // 初始化 UART 串口，波特率为 57600
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    /*
     * For examples (and inspiration), head to
     *
     *     https://github.com/Rahix/avr-hal/tree/main/examples
     *
     * NOTE: Not all examples were ported to all boards!  There is a good chance though, that code
     * for a different board can be adapted for yours.  The Arduino Uno currently has the most
     * examples available.
     */

    let mut led = pins.d13.into_output();

    loop {
        led.toggle();
        uwriteln!(&mut serial, "LED 已切换").unwrap();
        arduino_hal::delay_ms(100);
    }
}
