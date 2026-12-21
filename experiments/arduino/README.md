# Terrane on the Arduino UNO R4 WiFi

> [!WARNING]
> **Experimental, for the Arduino UNO R4 WiFi only.** This demo uses the board’s built-in 12×8 LED matrix and the Renesas UNO core. Other UNO models and ESP32 boards are not supported. Uploading replaces the sketch on the selected board.

The matrix scrolls **TERRANE** and a pixel heart while the separate built-in LED flashes twice per cycle. Send a new message or draw a picture over USB and the board keeps displaying it without a computer feeding it frames.

The important result is that **compiled Terrane code runs on the microcontroller**. The important limitation is that the Arduino sketch is still the application. It calls a Terrane library. You can’t yet hand `terrane run` an ordinary Terrane application and select a board.

## Try it

Run these commands from `experiments/arduino/` in a Linux checkout. Use the repository’s [pinned Rust toolchain](../../rust-toolchain.toml) through rustup and a native linker. The helper runs the Terrane compiler from this checkout, not a separately installed release.

### Without a board

1. Run `cargo run --locked --bin terrane -- test .` to test the pulse patterns, pixel boundaries and glyph layout on Linux. This needs no Arduino tools.
2. To build firmware, install [Arduino CLI](https://arduino.github.io/arduino-cli/latest/installation/) 1.x on `PATH`, then run `arduino-cli core install arduino:renesas_uno@1.6.0` and `rustup target add thumbv7em-none-eabihf`.
3. Run `python3 board.py build`. This compiles and links the sketch under `.trn/uno/` without accessing a device. The helper also looks for Arduino CLI in `.trn/bin/` if it isn’t on `PATH`.

### With an UNO R4 WiFi

Use a Python 3 environment with `pyserial` installed. Connect the board over USB, close any serial monitor using it, and run `arduino-cli board list`. Replace `PORT` below with the address listed for **your UNO R4 WiFi**, such as `/dev/ttyACM0`. The helper checks for the board identifier `arduino:renesas_uno:unor4wifi` at that address.

| Command | Effect |
| --- | --- |
| `python3 board.py upload PORT` | Rebuild, replace the sketch, then verify it over USB. |
| `python3 board.py verify PORT` | Exercise the existing firmware without flashing. This changes the display and pulse during the test, then restores the default marquee and double flash on success. |
| `python3 board.py message PORT "HELLO R4 *"` | Start a new scrolling message. `*` draws a heart. |
| `python3 board.py draw PORT < picture.txt` | Stop scrolling and display a still image. Supply eight lines of twelve characters each, using `#` for on and `.` for off. The first character is the top-left pixel. |
| `python3 board.py frame PORT` | Print a snapshot of the live scan buffer in the same eight-line format. |

Messages accept 1–64 ASCII characters: letters (displayed in uppercase), digits, spaces and `!*-./:?`. Send another message to resume scrolling after a drawing. Resetting the board restores the greeting. Neither command rewrites flash.

## What actually runs where

| Component | Responsibility today |
| --- | --- |
| [Terrane pulse logic](src/pulse.trn) | Read the high bit of an eight-beat pattern and rotate the pattern for the next beat. |
| [Terrane matrix logic](src/matrix.trn) | Look up glyph columns and scroll eight 12-bit rows together in a `uint128`. Masking the row edges prevents a pixel from spilling into the next row. |
| [Rust bridge](bridge.rs) | Expose four C-callable functions and convert between the packed Terrane frame and the driver’s three 32-bit words. |
| [Arduino sketch](uno/uno.ino) | Own startup, the main loop, timing, message storage, scroll position, serial command parsing, GPIO and the matrix driver. Even the greeting lives here. |
| [Linux helper](board.py) | Build and link the firmware, identify the board, upload the sketch and send or verify commands over USB. |

The [package](package.toml) is a prelude-free Terrane library with no hosted capabilities enabled for production. The helper uses `terrane rust` to emit `.trn/pulse.rs`, includes that output **unchanged** in a `no_std` Rust bridge, and compiles it to an Arm object for the Cortex-M4. Arduino’s build tools link the object with the sketch and board runtime. There’s no interpreter on the board.

An empty capability list and aborting panics don’t guarantee that arbitrary Terrane code can run without the hosted runtime. For example, the pulse needs wrapping byte addition. That operation now lowers directly to a native wrapping operation instead of pulling in arbitrary-precision integer support. Other operations can still require unavailable support and fail during the Arm build. The [host tests](tests/unit/) use a separate profile; passing them alone doesn’t establish that the firmware will link.

### What the checks prove

`verify` compares a still image and a scrolling T and heart against the buffer scanned by the matrix timer. It also sends all 256 pulse patterns and checks both the returned next pattern and the LED pin readback. The buffer check depends on the pinned driver’s layout. It tests the pixels presented to the driver, not whether each LED physically lights up.

The tested build used 55,660 bytes of flash and 7,036 bytes of global RAM for the **whole sketch**, including Arduino support. Those numbers are not the cost of Terrane alone or a measurement of peak stack use.

## What’s next: make Terrane the application

The goal is to write the application in Terrane, select a board, and build and run it without writing a new sketch. These are proposed experiments, not available CLI options or a commitment to a particular platform. General embedded compilation remains [explicitly deferred](../../docs/compiler-plan.md#explicitly-deferred).

### 1. Move the application loop into Terrane

Start with this demo rather than another blink example. Let Terrane own the greeting, pulse pattern, message buffer, serial parser, animation position and deadlines. Pass it elapsed time and incoming bytes and let it decide when to change a pin, publish a frame or send a reply. Keep device initialization and I/O in a small adapter. If the board requires `setup` and `loop`, those functions should know nothing about letters, hearts or pulse patterns.

Test the application on Linux with the same sequence of bytes and clock readings it would see on the board. Include a command split across several ticks, a timer wrap and a change from a still picture back to scrolling. Neither animation should stall while waiting for input.

### 2. Make freestanding compilation an explicit choice

Give the compiler enough information to check what the target can provide before invoking Rust. Separate support that needs no allocator from support that needs a heap or an operating system. Start with fixed-width values, bounded storage, control flow and error reporting that fits the device. If an operation needs unavailable support, point to the Terrane expression and explain why. Never silently narrow an exact integer or change checked arithmetic into wrapping arithmetic.

Keep hosted builds as the default. A Linux application shouldn’t need a cross-compiler or board SDK, and future Windows and macOS hosts shouldn’t inherit Arduino assumptions.

### 3. Separate board support from building and flashing

Put pin access, clocks, serial I/O and display operations behind reusable Terrane package interfaces. Keep pin numbers, timer allocation and the matrix’s three-word layout in the board implementation. An application should ask for a display only when it needs one.

Describe the processor target, calling convention, startup code, linker inputs, memory limits and upload tool separately from the application. The build should produce a firmware artifact without a connected device. Upload should be a separate, explicit operation that checks the selected board. That would replace the hand-assembled build in `board.py` without teaching the compiler about every board model.

### 4. Prove portability with two changes

- **Different application, same board:** Replace the marquee with a Terrane serial-controlled pulse sequencer. Build and flash it without editing Rust or C++.
- **Same application, different board:** Pick a specific ESP32 board with a controllable LED and serial connection. Run that same sequencer by changing only the board package and target configuration. Replay the pulse checks on both devices. Don’t make a 12×8 matrix a prerequisite for the portability test.

The first change proves the native adapter is reusable. The second proves the application is portable. Until both work, this is a working hardware experiment, not general Arduino support.
