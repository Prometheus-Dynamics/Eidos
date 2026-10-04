#[derive(eidos_core::OpParams)]
struct Config {
    #[param(range(1, 9))]
    radius: u32,
}

fn main() {}
