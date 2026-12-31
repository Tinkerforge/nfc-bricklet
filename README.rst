NFC Bricklet
============

This repository contains the firmware source code and the hardware design
files. The documentation generator configs can be found at
https://github.com/Tinkerforge/generators

Repository Content
------------------

software/:
 * examples/: Examples for all supported languages
 * build/: Compiled files
 * src/: Source code of firmware
 * Makefile: Makefile to build project

hardware/:
 * Contains KiCad project files and additionally schematics as PDF

datasheets/:
 * Contains datasheets for sensors and complex ICs that are used

Hardware
--------

The hardware is designed with the open source EDA Suite KiCad
(http://www.kicad.org). Before you are able to open the files,
you have to install the Tinkerforge kicad-libraries
(https://github.com/Tinkerforge/kicad-libraries). You can either clone
them directly in hardware/ or clone them in a separate folder and
symlink them into hardware/
(ln -s kicad_path/kicad-libraries project_path/hardware). After that you
can open the .pro file in hardware/ with KiCad and from there view and
modify the schematics and the PCB layout.

Software
--------

If you want to do your own Brick/Bricklet firmware development we highly
recommend that you use our build environment setup script and read the
tutorial (https://www.tinkerforge.com/en/doc/Tutorials/Tutorial_Build_Environment/Tutorial.html).

To compile the C code we recommend you to install the newest GNU Arm Embedded
Toolchain (https://launchpad.net/gcc-arm-embedded/+download).
You also need to install bricklib2 (https://github.com/Tinkerforge/bricklib2).

You can either clone it directly in software/src/ or clone it in a
separate folder and symlink it into software/src/
(ln -s bricklib_path/bricklib2 project_path/software/src/). Finally make sure to
have CMake installed (http://www.cmake.org/cmake/resources/software.html).

After that you can build the firmware by invoking make in software/.
The firmware (.zbin) can then be found in software/build/ and uploaded
with brickv (click button "Flashing" on start screen).

Virtual NFC Bricklet
--------------------

software/emulator/ runs this firmware on simulated hardware with a simulated
PN7150 and NFC tag. It is used to test the WARP4 firmware in esp-emulator
(https://github.com/espressif/esp-emulator) without hardware.

If clang and Rust with the wasm32-unknown-unknown target are installed, make
also creates software/build/nfc-bricklet-firmware.wasm. To build only this
file, use software/emulator/build.py.

- c/hardware.c replaces the hardware access of the firmware.
- src/pn7150.rs contains the PN7150 and the tag. Only the simple mode is
  supported. It can read the IDs of all tag types.
- The parts that are used by all Bricklets are in bricklib2/emulator/.
- Add new source files to build.py.

Copy the .wasm together with the .zbin to software/src/modules/nfc_bricklet/ in
esp32-firmware. The usage is described in software/test_runner/README.md there.
