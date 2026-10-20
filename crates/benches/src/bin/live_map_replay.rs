//! Replays a recorded video through the live mapper (`eidos-mapping`). The
//! usage and the output are described in `crates/mapping/src/live.rs`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    eidos_mapping::live::run(eidos_mapping::live::parse()?)
}
