use std::env;

pub mod array;
pub mod ml;
mod signal_processing;
mod util;

fn main() {
    unsafe {
        env::set_var("RUST_BACKTRACE", "full");
    }
}
