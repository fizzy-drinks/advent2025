use std::env::args;

mod d1;
mod d2;

fn main() {
    let mut args = args();
    let day = args.nth(1).unwrap_or("2".to_string());

    match day.as_str() {
        "1" => d1::main(&mut args),
        "2" => d2::main(&mut args),
        _ => panic!("Day {} not found", day),
    }
}
