#![cfg(feature = "rayon")]
//! Run with `cargo test -p eidos-aruco --features rayon`: FastEdge's preset
//! uses the rayon path, and the default build decodes these crops differently.

//! FastEdge on the AprilTag 36h11 path, end to end: a small crop from the
//! recorded test video with a low-contrast interior (a rejected detection)
//! must report nothing, and the real tags in the crops must still decode.
//! The env defaults are installed the way the FastEdge entry point installs
//! them, so the test runs the configuration that produced the video
//! measurements.
