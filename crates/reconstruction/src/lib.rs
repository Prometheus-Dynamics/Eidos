//! Dense reconstruction for Eidos: fusing depth images from posed cameras
//! into a truncated signed distance function (TSDF), and getting surfaces back out.
//!
//! This is the fusion and surface step of dense reconstruction
//! (`docs/reconstruction.md`). Depth images come from elsewhere (stereo,
//! multi-view depth); poses come from tracking or a solve. Everything is
//! geometry in a caller-defined reference frame.
//!
//! - [`TsdfVolume`]: the TSDF, in sparse blocks of 8x8x8 voxels found
//!   through a hash table (voxel hashing), with a configurable voxel size,
//!   truncation distance, weight cap, optional grey and a block limit.
//!   Plain caller-owned data.
//! - [`TsdfIntegrator`]: fuses a [`DepthImage`] (depth in metres per
//!   pixel, optional per-pixel weight and grey) taken by a pinhole or
//!   fisheye [`CameraCalibration`](eidos_calibration::CameraCalibration)
//!   at a `reference_from_camera` pose: blocks are allocated along each
//!   ray's truncation band, and every voxel of the visited blocks is
//!   projected through the lens model and folded into a weighted running
//!   average, with optional free-space carving and weight drop-off behind
//!   the surface.
//! - [`MeshExtractor`]: marching cubes over the allocated blocks into a
//!   [`TriangleMesh`] with shared vertices, gradient normals and grey; the
//!   case table is derived at compile time from one face rule, so meshes
//!   of closed surfaces are closed. [`extract_surface_points`] (or
//!   [`CloudExtractor`]) gives the surface voxels as a [`PointCloud`].
//!   An extractor kept for a volume rebuilds only the blocks integration
//!   changed since its last call.
//! - [`Raycaster`]: renders depth, normal and grey images of the volume
//!   from any pose ([`RenderedView`]), for checks and for tracking against
//!   the model.
//! - Export: PLY, ASCII or binary ([`write_mesh_ply`], [`write_cloud_ply`]),
//!   and a compact layout for web viewers ([`write_mesh_web`],
//!   [`write_cloud_web`]).
//!
//! The integrator, extractor and raycaster keep their scratch between
//! calls, so once a view's blocks exist, integrating, rendering and
//! extracting again allocate nothing. The kernels are scalar in every
//! build.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

#[cfg(test)]
mod accel;
mod blocks;
mod cleanup;
mod depth;
mod export;
mod hash;
mod integrate;
mod mc_table;
#[doc(hidden)]
pub use mc_table::marching_cubes_table;
mod mesh;
mod paged;
mod post;
mod raycast;
mod rays;
mod volume;

pub use blocks::ExtractionSync;
pub use cleanup::remove_small_components;
pub use depth::{DepthImage, ReconstructionError, ReconstructionResult};
pub use export::{
    PlyFormat, WEB_FLAG_GREY, WEB_FLAG_NORMALS, WEB_HEADER_BYTES, WEB_MESH_MAGIC, WEB_POINTS_MAGIC,
    WEB_VERSION, write_cloud_ply, write_cloud_web, write_mesh_ply, write_mesh_web,
};
pub use integrate::{IntegrationConfig, IntegrationReport, TsdfIntegrator, UpdatePlan};
pub use mesh::{
    CloudConfig, CloudExtractor, ExtractionConfig, MeshExtractor, MeshReads, PointCloud,
    TriangleMesh, extract_surface_points,
};
pub use post::{
    FillReport, PlanarConfig, PlanarReport, PostConfig, PostReport, SmoothConfig, fill_small_holes,
    flatten_planar_regions, post_process, remove_duplicate_surfaces, taubin_smooth,
};
pub use raycast::{RaycastConfig, Raycaster, RenderedView};
pub use volume::{
    BLOCK_COORD_LIMIT, BLOCK_SIDE, BLOCK_VOXELS, TsdfConfig, TsdfVolume, Voxel, VoxelCodec,
    VoxelStorage,
};

#[cfg(test)]
mod tests;
