# Eidos Examples

Examples are organized as the top-level `eidos-examples` package:

- `eidos-mask`: mask operations and image-prep examples
- `eidos-detectors`: detector composition examples

Run an example with:

```sh
cargo run -p eidos-examples --bin eidos_mask_threshold
cargo run -p eidos-examples --bin eidos_mask_image_threshold -- path/to/input.png
cargo run -p eidos-examples --features preview-window --bin eidos_mask_image_threshold -- path/to/input.png
cargo run -p eidos-examples --bin eidos_detectors_aruco_pose
```
