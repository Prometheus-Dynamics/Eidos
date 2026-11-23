use super::*;
#[cfg(feature = "json")]
pub fn write_debug_bundle<P: AsRef<Path>>(
    args: WriteDebugBundle<'_, P>,
) -> EidosResult<DebugBundleManifest> {
    args.frame.validate_plane_layouts()?;
    let directory = args.directory.as_ref();
    fs::create_dir_all(directory)?;

    let metadata_path = directory.join("metadata.json");
    write_frame_metadata_json(&metadata_path, args.frame, args.role)?;

    let raw_plane_directory = directory.join("planes");
    dump_raw_planes(DumpRawPlanes {
        frame: args.frame,
        directory: &raw_plane_directory,
        include_padding: args.include_padding,
    })?;

    let preview_path = if args.include_preview {
        write_debug_preview(args.frame, directory)?
    } else {
        None
    };

    Ok(DebugBundleManifest {
        schema_version: 1,
        metadata_path: "metadata.json".to_owned(),
        raw_plane_directory: "planes".to_owned(),
        preview_path,
        include_padding: args.include_padding,
    })
}

pub fn load_raw_frame<P: AsRef<Path>>(args: LoadRawFrame<'_, P>) -> EidosResult<FrameLease> {
    load_raw_frame_with_report(args).map(|(frame, _)| frame)
}

pub fn load_raw_frame_with_report<P: AsRef<Path>>(
    args: LoadRawFrame<'_, P>,
) -> EidosResult<(FrameLease, RawFrameLoadReport)> {
    let fourcc = parse_fourcc(&args.spec.fourcc)?;
    let resolution = Resolution::new(args.spec.width, args.spec.height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "raw fixture width and height must be non-zero",
        },
    )?;
    let format_class = FrameFormatClass::from_fourcc(fourcc);
    let visible_stride = visible_row_bytes(args.spec.width, format_class)
        .ok_or(EidosError::UnsupportedFormat { fourcc })?;
    if args.spec.stride < visible_stride {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw fixture stride is smaller than visible row bytes",
        });
    }
    let expected_padded_len = args.spec.stride.saturating_mul(args.spec.height as usize);
    let expected_visible_len = visible_stride.saturating_mul(args.spec.height as usize);
    let bytes = fs::read(args.path)?;
    if bytes.len() != expected_padded_len && bytes.len() != expected_visible_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw fixture byte length does not match spec",
        });
    }
    let input_includes_padding = bytes.len() == expected_padded_len;

    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Unknown, ColorRange::Unknown);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, args.spec.stride);
    let pool = BufferPool::with_limits(1, layout.len.max(1), 1);
    let meta =
        FrameMeta::new(format, args.spec.timestamp).with_mutability(FrameMutability::Mutable);
    let mut frame = FrameLease::single_plane(meta, pool.lease(), layout.len, args.spec.stride);
    {
        let mut planes = frame.planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "raw fixture frame has no writable plane",
            });
        };
        if bytes.len() == expected_padded_len {
            plane.data().copy_from_slice(&bytes);
        } else {
            for y in 0..args.spec.height as usize {
                let src_start = y * visible_stride;
                let dst_start = y * args.spec.stride;
                plane.data()[dst_start..dst_start + visible_stride]
                    .copy_from_slice(&bytes[src_start..src_start + visible_stride]);
            }
        }
    }
    frame.validate_plane_layouts()?;
    let mut state = eidos_core::CvMetricsState::new(CvOperationId::IoRawFrameDecode);
    state.set_level(eidos_core::CvMetricsLevel::Summary);
    let timer = state.begin(
        fourcc,
        fourcc,
        CvDimensions {
            width: args.spec.width,
            height: args.spec.height,
        },
        None,
    );
    state.select_path(CvPathKind::Native);
    state.select_backend(CvBackendKind::Scalar);
    state.record_pixels(
        u64::from(args.spec.width) * u64::from(args.spec.height),
        u64::from(args.spec.width) * u64::from(args.spec.height),
    );
    state.record_io_bytes(bytes.len() as u64, bytes.len() as u64);
    state.record_allocated_output(layout.len);
    state.finish(timer);
    let report = RawFrameLoadReport {
        schema_version: 1,
        source_format: "raw frame".to_owned(),
        output_fourcc: trim_fourcc(fourcc),
        width: args.spec.width,
        height: args.spec.height,
        output_stride: args.spec.stride,
        visible_row_bytes: visible_stride,
        padding_bytes_per_row: args.spec.stride.saturating_sub(visible_stride),
        input_includes_padding,
        bytes_read: bytes.len(),
        output_bytes_allocated: layout.len,
        metrics: state.metrics().clone(),
    };
    Ok((frame, report))
}

pub fn wrap_raw_frame_buffer(
    args: WrapRawFrameBuffer<'_>,
) -> EidosResult<(FrameLease, RawFrameLoadReport)> {
    let fourcc = parse_fourcc(&args.spec.fourcc)?;
    let resolution = Resolution::new(args.spec.width, args.spec.height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "raw fixture width and height must be non-zero",
        },
    )?;
    let format_class = FrameFormatClass::from_fourcc(fourcc);
    let visible_stride = visible_row_bytes(args.spec.width, format_class)
        .ok_or(EidosError::UnsupportedFormat { fourcc })?;
    if args.spec.stride < visible_stride {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw fixture stride is smaller than visible row bytes",
        });
    }
    let layout = plane_layout_with_stride(resolution.width, resolution.height, args.spec.stride);
    if args.data.len() != layout.len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "zero-copy raw frame buffer must include declared stride bytes",
        });
    }

    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Unknown);
    let meta =
        FrameMeta::new(format, args.spec.timestamp).with_mutability(FrameMutability::ReadOnly);
    let backing: std::sync::Arc<dyn ExternalBacking> =
        std::sync::Arc::new(RawFrameExternalBacking { data: args.data });
    let frame = FrameLease::from_external(meta, smallvec::smallvec![layout], backing);
    frame.validate_plane_layouts()?;

    let mut state = eidos_core::CvMetricsState::new(CvOperationId::IoRawFrameDecode);
    state.set_level(eidos_core::CvMetricsLevel::Summary);
    let timer = state.begin(
        fourcc,
        fourcc,
        CvDimensions {
            width: args.spec.width,
            height: args.spec.height,
        },
        None,
    );
    state.select_path(CvPathKind::Native);
    state.select_backend(CvBackendKind::ScalarSpecialized);
    state.record_pixels(
        u64::from(args.spec.width) * u64::from(args.spec.height),
        u64::from(args.spec.width) * u64::from(args.spec.height),
    );
    state.record_io_bytes(layout.len as u64, 0);
    state.record_borrowed_output();
    state.finish(timer);

    let report = RawFrameLoadReport {
        schema_version: 1,
        source_format: "external raw frame".to_owned(),
        output_fourcc: trim_fourcc(fourcc),
        width: args.spec.width,
        height: args.spec.height,
        output_stride: args.spec.stride,
        visible_row_bytes: visible_stride,
        padding_bytes_per_row: args.spec.stride.saturating_sub(visible_stride),
        input_includes_padding: true,
        bytes_read: 0,
        output_bytes_allocated: 0,
        metrics: state.metrics().clone(),
    };
    Ok((frame, report))
}

struct RawFrameExternalBacking {
    data: std::sync::Arc<[u8]>,
}

impl ExternalBacking for RawFrameExternalBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.data.as_ref())
    }

    fn backing_bytes(&self) -> Option<usize> {
        Some(self.data.len())
    }

    fn backing_kind(&self) -> &'static str {
        "eidos-io-raw-frame"
    }
}

#[cfg(feature = "json")]
pub fn read_raw_frame_spec(path: impl AsRef<Path>) -> EidosResult<RawFrameSpec> {
    let file = File::open(path)?;
    serde_json::from_reader(file)
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}

#[cfg(feature = "json")]
pub fn write_raw_frame_spec(path: impl AsRef<Path>, spec: &RawFrameSpec) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, spec).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(feature = "json")]
pub fn load_raw_frame_with_sidecar<P: AsRef<Path>, Q: AsRef<Path>>(
    args: LoadRawFrameWithSidecar<P, Q>,
) -> EidosResult<FrameLease> {
    let spec = read_raw_frame_spec(args.sidecar_path)?;
    load_raw_frame(LoadRawFrame {
        path: args.raw_path,
        spec: &spec,
    })
}

#[cfg(feature = "json")]
pub fn write_fixture_bundle<P: AsRef<Path>>(
    args: WriteFixtureBundle<'_, P>,
) -> EidosResult<FixtureBundleManifest> {
    args.frame.validate_plane_layouts()?;
    let directory = args.directory.as_ref();
    fs::create_dir_all(directory)?;
    let raw_plane_directory = directory.join("planes");
    dump_raw_planes(DumpRawPlanes {
        frame: args.frame,
        directory: &raw_plane_directory,
        include_padding: args.include_padding,
    })?;

    let descriptor = args.frame.descriptor();
    let planes = descriptor
        .planes
        .iter()
        .enumerate()
        .map(|(index, plane)| FixturePlaneManifest {
            index,
            path: format!("planes/plane-{index}.raw"),
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    let manifest = FixtureBundleManifest {
        schema_version: 1,
        fourcc: descriptor.fourcc.to_string().trim_end().to_owned(),
        width: descriptor.width,
        height: descriptor.height,
        timestamp: descriptor.timestamp,
        raw_plane_directory: "planes".to_owned(),
        include_padding: args.include_padding,
        planes,
    };
    write_fixture_bundle_manifest(directory.join("manifest.json"), &manifest)?;
    Ok(manifest)
}

#[cfg(feature = "json")]
pub fn read_fixture_bundle_manifest(path: impl AsRef<Path>) -> EidosResult<FixtureBundleManifest> {
    let file = File::open(path)?;
    serde_json::from_reader(file)
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}

#[cfg(feature = "json")]
pub fn write_fixture_bundle_manifest(
    path: impl AsRef<Path>,
    manifest: &FixtureBundleManifest,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, manifest).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(feature = "json")]
pub fn load_fixture_bundle<P: AsRef<Path>>(args: LoadFixtureBundle<P>) -> EidosResult<FrameLease> {
    let directory = args.directory.as_ref();
    let manifest = read_fixture_bundle_manifest(directory.join("manifest.json"))?;
    load_fixture_bundle_from_manifest(directory, &manifest)
}

pub fn dump_raw_planes<P: AsRef<Path>>(args: DumpRawPlanes<'_, P>) -> EidosResult<()> {
    args.frame.validate_plane_layouts()?;
    fs::create_dir_all(args.directory.as_ref())?;
    let planes = args.frame.planes();
    for (index, plane) in planes.into_iter().enumerate() {
        let path = args.directory.as_ref().join(format!("plane-{index}.raw"));
        let mut file = File::create(path)?;
        if args.include_padding {
            file.write_all(plane.data())?;
            continue;
        }
        let shape = args.frame.plane_shape(index)?;
        for row in args.frame.visible_rows(index)?.iter().take(shape.height) {
            file.write_all(row.data())?;
        }
    }
    Ok(())
}

pub fn stream_raw_planes<W: Write>(
    frame: &FrameLease,
    writer: &mut W,
    include_padding: bool,
) -> EidosResult<RawPlaneStreamReport> {
    frame.validate_plane_layouts()?;
    let mut bytes_written = 0usize;
    let planes = frame.planes();
    let plane_count = planes.len();
    for (index, plane) in planes.into_iter().enumerate() {
        if include_padding {
            writer.write_all(plane.data())?;
            bytes_written = bytes_written.saturating_add(plane.data().len());
            continue;
        }
        let shape = frame.plane_shape(index)?;
        for row in frame.visible_rows(index)?.iter().take(shape.height) {
            writer.write_all(row.data())?;
            bytes_written = bytes_written.saturating_add(row.data().len());
        }
    }
    Ok(RawPlaneStreamReport {
        schema_version: 1,
        plane_count,
        bytes_written,
        include_padding,
    })
}

pub fn raw_plane_sidecar(
    frame: &FrameLease,
    include_padding: bool,
) -> EidosResult<RawPlaneSidecar> {
    frame.validate_plane_layouts()?;
    let descriptor = frame.descriptor();
    let planes = descriptor
        .planes
        .iter()
        .enumerate()
        .map(|(index, plane)| FixturePlaneManifest {
            index,
            path: format!("plane-{index}.raw"),
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    Ok(RawPlaneSidecar {
        schema_version: 1,
        fourcc: trim_fourcc(descriptor.fourcc),
        width: descriptor.width,
        height: descriptor.height,
        include_padding,
        planes,
    })
}

#[cfg(feature = "json")]
pub fn write_raw_plane_sidecar(
    path: impl AsRef<Path>,
    sidecar: &RawPlaneSidecar,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, sidecar).map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(feature = "json")]
pub(super) fn load_fixture_bundle_from_manifest(
    directory: &Path,
    manifest: &FixtureBundleManifest,
) -> EidosResult<FrameLease> {
    if manifest.schema_version != 1 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle schema version is unsupported",
        });
    }
    if manifest.planes.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle must contain at least one plane",
        });
    }
    for (expected, plane) in manifest.planes.iter().enumerate() {
        if plane.index != expected {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fixture bundle plane indices must be contiguous",
            });
        }
    }

    let fourcc = parse_fourcc(&manifest.fourcc)?;
    let resolution = Resolution::new(manifest.width, manifest.height).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "fixture bundle width and height must be non-zero",
        },
    )?;
    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Unknown);
    let meta = FrameMeta::new(format, manifest.timestamp).with_mutability(FrameMutability::Mutable);
    let layouts: SmallVec<[PlaneLayout; 3]> = manifest
        .planes
        .iter()
        .map(|plane| PlaneLayout {
            offset: plane.offset,
            len: plane.len,
            stride: plane.stride,
        })
        .collect();
    let max_len = layouts
        .iter()
        .map(|layout| layout.offset.saturating_add(layout.len))
        .max()
        .unwrap_or(1)
        .max(1);
    let pool = BufferPool::with_limits(layouts.len().max(1), max_len, layouts.len());
    let buffers = layouts
        .iter()
        .map(|layout| {
            let mut lease = pool.lease();
            lease.resize(layout.offset.saturating_add(layout.len));
            lease
        })
        .collect();
    let mut frame = FrameLease::multi_plane(meta, buffers, layouts);
    let shapes = (0..manifest.planes.len())
        .map(|index| frame.plane_shape(index))
        .collect::<Result<Vec<_>, _>>()?;
    {
        let mut planes = frame.planes_mut();
        for (manifest_plane, shape) in manifest.planes.iter().zip(shapes.iter()) {
            let bytes = fs::read(directory.join(&manifest_plane.path))?;
            let Some(plane) = planes.get_mut(manifest_plane.index) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "fixture bundle references a missing plane",
                });
            };
            if bytes.len() == manifest_plane.len {
                plane.data().copy_from_slice(&bytes);
                continue;
            }

            let visible_len = shape.row_bytes.saturating_mul(shape.height);
            if bytes.len() != visible_len {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "fixture bundle plane byte length does not match manifest",
                });
            }
            for y in 0..shape.height {
                let src_start = y * shape.row_bytes;
                let dst_start = y * shape.stride;
                plane.data()[dst_start..dst_start + shape.row_bytes]
                    .copy_from_slice(&bytes[src_start..src_start + shape.row_bytes]);
            }
        }
    }
    frame.validate_plane_layouts()?;
    Ok(frame)
}

pub(super) fn parse_fourcc(value: &str) -> EidosResult<FourCc> {
    let normalized = match value {
        "R8" => "R8  ",
        other => other,
    };
    FourCc::from_str(normalized).map_err(|_| EidosError::InvalidFrameDescriptor {
        reason: "raw fixture fourcc must be a known FourCC string",
    })
}
