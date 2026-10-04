#[derive(eidos_core::OpParams)]
struct Config {
    #[param(default = 2, step = 1)]
    radius: u32,
}

fn main() {}
