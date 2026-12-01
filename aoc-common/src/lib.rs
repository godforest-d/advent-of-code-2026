use std::{fmt::Display, time::Instant};

pub fn timed<T: Display>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    println!("{label}: {result}   [{:.3?}]", start.elapsed());
    result
}
