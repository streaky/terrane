#![no_std]
#![no_main]
esp_bootloader_esp_idf::esp_app_desc!();
#[panic_handler]
fn __terrane_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
#[esp_hal::main]
fn __terrane_start() -> ! {
    main();
    loop {
        core::hint::spin_loop();
    }
}
