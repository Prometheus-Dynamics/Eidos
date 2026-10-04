#[derive(Clone, Copy, eidos_core::ParamEnum)]
enum Border {
    Clamp,
    Mirror,
}

#[derive(eidos_core::OpParams)]
struct Config {
    #[param(default = Border::Clamp, range(0, 1))]
    border: Border,
}

fn main() {}
