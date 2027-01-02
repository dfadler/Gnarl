#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| gnarl_fuzz::custom(data));
