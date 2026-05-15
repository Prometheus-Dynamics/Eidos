# eidos-contour Task List

Contour crate. This crate owns mask-to-contour extraction, contour hierarchy, polygon simplification, contour measurement, shape descriptors, and generic 2D shape candidates derived from masks. Detector-specific classification stays in `eidos-detectors`; marker semantics stay in `eidos-aruco`.

## Identity

- [x] Own mask-to-contour extraction.
- [x] Own contour measurement, filtering, and simplification.
- [x] Own generic quad/candidate shape extraction for detectors.
- [x] Own convex and enclosing primitive measurements.
- [x] Keep frame sampling and marker decoding out of this crate.

## CV Method Ownership

- [x] Contour extraction
  - [x] External-only mode
  - [x] Hierarchy entries
  - [x] ROI origin propagation
  - [x] Suzuki-Abe-style hierarchy audit helper
  - [ ] Full Suzuki-Abe parity audit
  - [ ] 4/8-connectivity policy
  - [ ] Hole/child traversal APIs
  - [ ] Allocation-free point reuse
  - [ ] Benchmark/regression coverage
- [x] Contour measurement
  - [x] Bounds
  - [x] Point count
  - [x] Area/perimeter
  - [x] Centroid/shape class first cut
  - [x] Spatial moments
    - [x] Raw point-set moments through third order
  - [x] Hu moments
    - [x] Seven invariant moments from normalized central moments
  - [x] Circularity/solidity/extent/eccentricity
  - [x] Orientation/major-minor axis
  - [ ] Benchmark/regression coverage
- [x] Contour filtering
  - [x] Bounds/point count
  - [x] Area/perimeter
  - [x] Largest contour selection by area/point count/bounds
  - [x] Convexity
  - [x] Aspect ratio
  - [ ] Hierarchy/hole policy
  - [ ] Shape descriptor predicates
  - [x] Stable ranking and top-N selection
  - [x] Custom metric hook
  - [ ] Benchmark/regression coverage
- [x] Polygon approximation
  - [x] Douglas-Peucker
  - [x] Open/closed contours
  - [ ] Topology-preserving simplification
  - [ ] Convex-only simplification mode
  - [ ] Curvature/keypoint simplification
  - [ ] Benchmark/regression coverage
- [ ] Convex geometry
  - [x] Convex hull
    - [x] Monotonic-chain first cut
  - [x] Convexity defects
    - [x] Farthest-depth first cut against hull edges
  - [x] Convexity test
    - [x] Winding sign consistency
  - [x] Min-area rectangle
    - [x] Hull-edge rotation scan
  - [x] Enclosing circle
    - [x] Incremental first cut
  - [ ] Enclosing triangle decision
  - [ ] Rotated rectangle intersection
  - [ ] Benchmark/regression coverage
- [ ] Quad candidate extraction
  - [x] Approx-poly-to-quad conversion
    - [x] Four-point convex hull candidate path
  - [x] Corner ordering
    - [x] Monotonic hull order
  - [x] Square/rectangle scoring
    - [x] Extent score first cut
  - [x] Perspective sanity checks
    - [x] Positive-area rejection
  - [ ] Border margin and min-size policies
  - [ ] Candidate quality fields for detectors
  - [ ] Benchmark/regression coverage
- [ ] Shape matching
  - [x] Hu-moment distance
  - [ ] Template contour matching
  - [ ] Hausdorff-like distance decision
  - [ ] Shape context decision
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] Input: R8/GREY `MaskFrame`
- [x] Optional binary threshold view over luma sources stays a detector/filter composition, not contour-owned.
- [x] Output structs must be independent of ArUco and reusable by any detector.
