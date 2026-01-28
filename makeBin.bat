arm-none-eabi-objcopy -O ihex target/thumbv7em-none-eabihf/release/testRNG testRNG.hex
arm-none-eabi-objcopy -O binary --strip-all  target/thumbv7em-none-eabihf/release/testRNG testRNG.bin

rem arm-none-eabi-readelf -S target/thumbv7em-none-eabihf/release/testRNG


arm-none-eabi-objcopy -O ihex target/thumbv7em-none-eabihf/debug/testRNG testRNG_d.hex
arm-none-eabi-objcopy -O binary --strip-all  target/thumbv7em-none-eabihf/debug/testRNG testRNG_d.bin



