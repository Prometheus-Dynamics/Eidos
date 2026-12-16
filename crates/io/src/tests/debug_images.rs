use super::*;

#[test]
#[cfg(feature = "json")]
pub(super) fn fixture_bundle_saves_manifest_and_round_trips_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .stride_padding(1)
    .build()
    .expect("frame");
    frame
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .copy_from_slice(&[1, 2, 9, 3, 4, 8]);
    let base = std::env::temp_dir().join(format!("eidos-fixture-{}", std::process::id()));

    let manifest =
        write_fixture_bundle(WriteFixtureBundle::new(&frame, &base)).expect("fixture bundle");
    let loaded = load_fixture_bundle(LoadFixtureBundle { directory: &base }).expect("load");

    assert_eq!(
        manifest,
        FixtureBundleManifest {
            schema_version: 1,
            fourcc: "R8".to_owned(),
            width: 2,
            height: 2,
            timestamp: 0,
            raw_plane_directory: "planes".to_owned(),
            include_padding: true,
            planes: vec![FixturePlaneManifest {
                index: 0,
                path: "planes/plane-0.raw".to_owned(),
                offset: 0,
                len: 6,
                stride: 3,
            }],
        }
    );
    assert_eq!(
        fs::read(base.join("planes").join("plane-0.raw")).expect("raw"),
        [1, 2, 9, 3, 4, 8]
    );
    let plane = loaded.planes().pop().expect("loaded plane");
    assert_eq!(plane.data(), &[1, 2, 9, 3, 4, 8]);
    let _ = fs::remove_dir_all(base);
}

#[test]
#[cfg(feature = "json")]
pub(super) fn fixture_bundle_can_load_visible_bytes_and_reconstruct_padding() {
    let base = std::env::temp_dir().join(format!("eidos-fixture-visible-{}", std::process::id()));
    fs::create_dir_all(base.join("planes")).expect("dir");
    fs::write(base.join("planes").join("plane-0.raw"), [1, 2, 3, 4]).expect("raw");
    write_fixture_bundle_manifest(
        base.join("manifest.json"),
        &FixtureBundleManifest {
            schema_version: 1,
            fourcc: "R8".to_owned(),
            width: 2,
            height: 2,
            timestamp: 77,
            raw_plane_directory: "planes".to_owned(),
            include_padding: false,
            planes: vec![FixturePlaneManifest {
                index: 0,
                path: "planes/plane-0.raw".to_owned(),
                offset: 0,
                len: 6,
                stride: 3,
            }],
        },
    )
    .expect("manifest");

    let loaded = load_fixture_bundle(LoadFixtureBundle { directory: &base }).expect("load");

    assert_eq!(loaded.timestamp_ns(), 77);
    let plane = loaded.planes().pop().expect("loaded plane");
    assert_eq!(plane.data(), &[1, 2, 0, 3, 4, 0]);
    let _ = fs::remove_dir_all(base);
}

#[test]
#[cfg(feature = "json")]
pub(super) fn fixture_bundle_rejects_unsupported_schema() {
    let base = std::env::temp_dir().join(format!("eidos-fixture-bad-{}", std::process::id()));
    fs::create_dir_all(&base).expect("dir");
    write_fixture_bundle_manifest(
        base.join("manifest.json"),
        &FixtureBundleManifest {
            schema_version: 999,
            fourcc: "R8".to_owned(),
            width: 1,
            height: 1,
            timestamp: 0,
            raw_plane_directory: "planes".to_owned(),
            include_padding: true,
            planes: vec![FixturePlaneManifest {
                index: 0,
                path: "planes/plane-0.raw".to_owned(),
                offset: 0,
                len: 1,
                stride: 1,
            }],
        },
    )
    .expect("manifest");

    let err = match load_fixture_bundle(LoadFixtureBundle { directory: &base }) {
        Ok(_) => panic!("unsupported schema should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    let _ = fs::remove_dir_all(base);
}

#[test]
#[cfg(feature = "json")]
pub(super) fn fixture_bundle_rejects_empty_planes_non_contiguous_indices_and_bad_lengths() {
    let base = std::env::temp_dir().join(format!("eidos-fixture-invalid-{}", std::process::id()));
    fs::create_dir_all(base.join("planes")).expect("dir");

    write_fixture_bundle_manifest(
        base.join("manifest.json"),
        &FixtureBundleManifest {
            schema_version: 1,
            fourcc: "R8".to_owned(),
            width: 1,
            height: 1,
            timestamp: 0,
            raw_plane_directory: "planes".to_owned(),
            include_padding: true,
            planes: vec![],
        },
    )
    .expect("empty manifest");
    let err = match load_fixture_bundle(LoadFixtureBundle { directory: &base }) {
        Ok(_) => panic!("empty fixture planes should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    write_fixture_bundle_manifest(
        base.join("manifest.json"),
        &FixtureBundleManifest {
            schema_version: 1,
            fourcc: "R8".to_owned(),
            width: 1,
            height: 1,
            timestamp: 0,
            raw_plane_directory: "planes".to_owned(),
            include_padding: true,
            planes: vec![FixturePlaneManifest {
                index: 1,
                path: "planes/plane-1.raw".to_owned(),
                offset: 0,
                len: 1,
                stride: 1,
            }],
        },
    )
    .expect("non-contiguous manifest");
    let err = match load_fixture_bundle(LoadFixtureBundle { directory: &base }) {
        Ok(_) => panic!("non-contiguous plane index should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    fs::write(base.join("planes").join("plane-0.raw"), [1, 2]).expect("bad raw");
    write_fixture_bundle_manifest(
        base.join("manifest.json"),
        &FixtureBundleManifest {
            schema_version: 1,
            fourcc: "R8".to_owned(),
            width: 1,
            height: 1,
            timestamp: 0,
            raw_plane_directory: "planes".to_owned(),
            include_padding: true,
            planes: vec![FixturePlaneManifest {
                index: 0,
                path: "planes/plane-0.raw".to_owned(),
                offset: 0,
                len: 1,
                stride: 1,
            }],
        },
    )
    .expect("bad-length manifest");
    let err = match load_fixture_bundle(LoadFixtureBundle { directory: &base }) {
        Ok(_) => panic!("bad fixture plane length should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let _ = fs::remove_dir_all(base);
}

#[test]
pub(super) fn pgm_writer_outputs_visible_luma_without_padding() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .stride_padding(2)
    .pattern(eidos_test_fixtures::FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let path = std::env::temp_dir().join(format!("eidos-pgm-{}.pgm", std::process::id()));

    write_pgm(WriteDebugImage {
        frame: (&frame).into(),
        path: &path,
    })
    .expect("pgm");

    let data = fs::read(&path).expect("pgm bytes");
    assert_eq!(&data, b"P5\n2 1\n255\n\x00\x01");
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn pgm_roi_writer_crops_luma_debug_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build()
    .expect("frame");
    frame
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .copy_from_slice(&[1, 2, 3, 4, 5, 6]);
    let path = std::env::temp_dir().join(format!("eidos-pgm-roi-{}.pgm", std::process::id()));

    let report = write_pgm_roi_with_report(WriteDebugImageRoi {
        frame: (&frame).into(),
        path: &path,
        roi: FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("pgm roi");

    assert_eq!(
        fs::read(&path).expect("pgm"),
        b"P5\n2 2\n255\n\x02\x03\x05\x06"
    );
    assert_eq!(report.operations, vec!["crop ROI".to_owned()]);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_writer_outputs_rgb_from_bgr_source() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[3, 2, 1]));
    let path = std::env::temp_dir().join(format!("eidos-ppm-{}.ppm", std::process::id()));

    write_ppm(WriteDebugImage {
        frame: (&frame).into(),
        path: &path,
    })
    .expect("ppm");

    let data = fs::read(&path).expect("ppm bytes");
    assert_eq!(&data, b"P6\n1 1\n255\n\x01\x02\x03");
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_roi_writer_crops_and_reorders_debug_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..6].copy_from_slice(&[3, 2, 1, 6, 5, 4]));
    let path = std::env::temp_dir().join(format!("eidos-ppm-roi-{}.ppm", std::process::id()));

    let report = write_ppm_roi_with_report(WriteDebugImageRoi {
        frame: (&frame).into(),
        path: &path,
        roi: FrameRoi {
            x: 1,
            y: 0,
            width: 1,
            height: 1,
        },
    })
    .expect("ppm roi");

    assert_eq!(fs::read(&path).expect("ppm"), b"P6\n1 1\n255\n\x04\x05\x06");
    assert_eq!(
        report.operations,
        vec!["reorder BGR to RGB".to_owned(), "crop ROI".to_owned()]
    );
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_writer_reports_no_conversion_for_rgb_source() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(eidos_test_fixtures::FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..3].copy_from_slice(&[1, 2, 3]));
    let path =
        std::env::temp_dir().join(format!("eidos-ppm-report-rgb-{}.ppm", std::process::id()));

    let report = write_ppm_with_report(WriteDebugImage {
        frame: (&frame).into(),
        path: &path,
    })
    .expect("ppm");

    assert_eq!(
        report,
        DebugImageWriteReport {
            schema_version: 1,
            source_fourcc: "RG24".to_owned(),
            output_format: "PPM".to_owned(),
            output_channels: "RGB".to_owned(),
            converted_channels: false,
            dropped_alpha: false,
            operations: Vec::new(),
        }
    );
    let _ = fs::remove_file(path);
}

#[test]
#[cfg(feature = "json")]
pub(super) fn ppm_writer_reports_bgra_reorder_and_alpha_drop() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgra)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[0..4].copy_from_slice(&[3, 2, 1, 99]));
    let base = std::env::temp_dir().join(format!("eidos-ppm-report-bgra-{}", std::process::id()));
    let ppm_path = base.with_extension("ppm");
    let report_path = base.with_extension("json");

    let report = write_ppm_with_report(WriteDebugImage {
        frame: (&frame).into(),
        path: &ppm_path,
    })
    .expect("ppm");
    write_debug_image_report(&report_path, &report).expect("report");

    assert_eq!(
        fs::read(&ppm_path).expect("ppm"),
        b"P6\n1 1\n255\n\x01\x02\x03"
    );
    assert_eq!(report.source_fourcc, "BGRA");
    assert_eq!(report.output_format, "PPM");
    assert!(report.converted_channels);
    assert!(report.dropped_alpha);
    assert_eq!(
        report.operations,
        vec![
            "reorder BGR to RGB".to_owned(),
            "drop alpha channel".to_owned()
        ]
    );
    let decoded: DebugImageWriteReport =
        serde_json::from_str(&fs::read_to_string(&report_path).expect("json"))
            .expect("decoded report");
    assert_eq!(decoded, report);
    let _ = fs::remove_file(ppm_path);
    let _ = fs::remove_file(report_path);
}

#[test]
pub(super) fn ppm_writer_outputs_one_column_bgra_without_padding_or_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 3,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgra)
    .stride_padding(2)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let pixel = match y {
                0 => [30, 20, 10, 99],
                1 => [60, 50, 40, 88],
                _ => [90, 80, 70, 77],
            };
            row.data()[0..4].copy_from_slice(&pixel);
        });
    let path = std::env::temp_dir().join(format!(
        "eidos-ppm-one-column-bgra-{}.ppm",
        std::process::id()
    ));

    let report = write_ppm_with_report(WriteDebugImage {
        frame: (&frame).into(),
        path: &path,
    })
    .expect("ppm");

    assert_eq!(
        fs::read(&path).expect("ppm"),
        b"P6\n1 3\n255\n\x0a\x14\x1e\x28\x32\x3c\x46\x50\x5a"
    );
    assert_eq!(report.source_fourcc, "BGRA");
    assert!(report.converted_channels);
    assert!(report.dropped_alpha);
    assert_eq!(
        report.operations,
        vec![
            "reorder BGR to RGB".to_owned(),
            "drop alpha channel".to_owned()
        ]
    );
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_writer_rejects_unsupported_format() {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");

    let err = write_ppm(WriteDebugImage {
        frame: (&frame).into(),
        path: std::env::temp_dir().join("unused.ppm"),
    })
    .expect_err("R8 should not be PPM");

    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
pub(super) fn pgm_loader_reads_binary_luma_fixture() {
    let path = std::env::temp_dir().join(format!("eidos-load-pgm-{}.pgm", std::process::id()));
    fs::write(&path, b"P5\n# fixture comment\n2 2\n255\n\x01\x02\x03\x04").expect("pgm");

    let frame = load_pgm(LoadDebugImage {
        path: &path,
        timestamp: 44,
    })
    .expect("load pgm");

    assert_eq!(frame.descriptor().fourcc, FourCc::R8);
    assert_eq!(frame.descriptor().width, 2);
    assert_eq!(frame.descriptor().height, 2);
    assert_eq!(frame.timestamp_ns(), 44);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(plane.stride(), 2);
    assert_eq!(plane.data(), &[1, 2, 3, 4]);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn pgm_loader_report_records_output_format_and_allocation() {
    let path =
        std::env::temp_dir().join(format!("eidos-load-pgm-report-{}.pgm", std::process::id()));
    let bytes = b"P5\n2 2\n255\n\x01\x02\x03\x04";
    fs::write(&path, bytes).expect("pgm");

    let (frame, report) = load_pgm_with_report(LoadDebugImage {
        path: &path,
        timestamp: 55,
    })
    .expect("load pgm");

    assert_eq!(frame.descriptor().fourcc, FourCc::R8);
    assert_eq!(report.schema_version, 1);
    assert_eq!(report.source_format, "PGM");
    assert_eq!(report.output_fourcc, "R8");
    assert_eq!(report.output_channels, "Y");
    assert_eq!(report.width, 2);
    assert_eq!(report.height, 2);
    assert_eq!(report.encoded_bytes_read, bytes.len());
    assert_eq!(report.decoded_bytes_written, 4);
    assert!(!report.converted_channels);
    assert!(!report.materialized_intermediate);
    assert_eq!(report.metrics.operation_id, CvOperationId::IoPgmDecode);
    assert_eq!(report.metrics.input_format, None);
    assert_eq!(report.metrics.output_format, Some(FourCc::R8));
    assert_eq!(report.metrics.selected_path, CvPathKind::Native);
    assert_eq!(report.metrics.selected_backend, CvBackendKind::Scalar);
    assert_eq!(report.metrics.output_storage, CvOutputStorage::Allocated);
    assert_eq!(report.metrics.counters.input_bytes_read, bytes.len() as u64);
    assert_eq!(report.metrics.counters.output_bytes_written, 4);
    assert_eq!(report.metrics.counters.output_bytes_allocated, 4);
    assert_eq!(report.metrics.counters.output_allocations, 1);
    assert_eq!(report.metrics.counters.conversions, 0);
    assert_eq!(report.metrics.counters.materializations, 0);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_loader_reads_binary_rgb_fixture() {
    let path = std::env::temp_dir().join(format!("eidos-load-ppm-{}.ppm", std::process::id()));
    fs::write(&path, b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06").expect("ppm");

    let frame = load_ppm(LoadDebugImage::new(&path)).expect("load ppm");

    assert_eq!(frame.descriptor().fourcc, FourCc::RGB3);
    assert_eq!(frame.descriptor().width, 2);
    assert_eq!(frame.descriptor().height, 1);
    assert_eq!(frame.format().color, ColorSpace::Srgb);
    let plane = frame.planes().pop().expect("plane");
    assert_eq!(plane.stride(), 6);
    assert_eq!(plane.data(), &[1, 2, 3, 4, 5, 6]);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn ppm_loader_report_records_rgb_decode_without_materialization() {
    let path =
        std::env::temp_dir().join(format!("eidos-load-ppm-report-{}.ppm", std::process::id()));
    let bytes = b"P6\n2 1\n255\n\x01\x02\x03\x04\x05\x06";
    fs::write(&path, bytes).expect("ppm");

    let (_frame, report) = load_ppm_with_report(LoadDebugImage::new(&path)).expect("load ppm");

    assert_eq!(report.source_format, "PPM");
    assert_eq!(report.output_fourcc, "RGB3");
    assert_eq!(report.output_channels, "RGB");
    assert_eq!(report.encoded_bytes_read, bytes.len());
    assert_eq!(report.decoded_bytes_written, 6);
    assert_eq!(report.metrics.operation_id, CvOperationId::IoPpmDecode);
    assert_eq!(report.metrics.input_format, None);
    assert_eq!(report.metrics.output_format, Some(FourCc::RGB3));
    assert_eq!(report.metrics.counters.input_bytes_read, bytes.len() as u64);
    assert_eq!(report.metrics.counters.output_bytes_written, 6);
    assert_eq!(report.metrics.counters.output_bytes_allocated, 6);
    assert_eq!(report.metrics.counters.conversions, 0);
    assert_eq!(report.metrics.counters.materializations, 0);
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn pnm_loader_rejects_non_8bit_fixture() {
    let path =
        std::env::temp_dir().join(format!("eidos-load-pgm-16bit-{}.pgm", std::process::id()));
    fs::write(&path, b"P5\n1 1\n1023\n\x00\x00").expect("pgm");

    let err = match load_pgm(LoadDebugImage::new(&path)) {
        Ok(_) => panic!("non-8bit PGM should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn pnm_loader_rejects_mismatched_raster_length() {
    let path =
        std::env::temp_dir().join(format!("eidos-load-ppm-short-{}.ppm", std::process::id()));
    fs::write(&path, b"P6\n2 1\n255\n\x01\x02\x03").expect("ppm");

    let err = match load_ppm(LoadDebugImage::new(&path)) {
        Ok(_) => panic!("short PPM should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    let _ = fs::remove_file(path);
}

#[test]
pub(super) fn pnm_writers_round_trip_through_their_loaders() {
    // Padded luma: only the visible 37 columns of each row are written.
    let mut luma = FrameFixture::new(FixtureSize {
        width: 37,
        height: 5,
    })
    .stride_padding(3)
    .build()
    .expect("luma frame");
    luma.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().take(37).enumerate() {
                *value = (y * 53 + x * 7) as u8;
            }
        });
    let mut expected_luma = Vec::with_capacity(37 * 5);
    for y in 0..5usize {
        for x in 0..37usize {
            expected_luma.push((y * 53 + x * 7) as u8);
        }
    }
    let pgm = std::env::temp_dir().join(format!("eidos-pgm-roundtrip-{}.pgm", std::process::id()));
    write_pgm(WriteDebugImage {
        frame: (&luma).into(),
        path: &pgm,
    })
    .expect("pgm");
    let bytes = fs::read(&pgm).expect("pgm bytes");
    assert_eq!(&bytes[..12], b"P5\n37 5\n255\n");
    assert_eq!(bytes.len(), 12 + 37 * 5);
    let loaded = load_pgm(LoadDebugImage::new(&pgm)).expect("load pgm");
    assert_eq!(loaded.planes().pop().expect("plane").data(), &expected_luma);
    let _ = fs::remove_file(pgm);

    // Packed BGR: the writer reorders to RGB and the loader reads it back.
    let mut bgr = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .format(eidos_test_fixtures::FixtureFormat::Bgr3)
    .build()
    .expect("bgr frame");
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let data = row.data();
            for x in 0..4usize {
                let p = (y * 4 + x) as u8;
                data[x * 3..x * 3 + 3].copy_from_slice(&[p, p + 1, p + 2]);
            }
        });
    let mut expected_rgb = Vec::with_capacity(4 * 3 * 3);
    for p in 0..12u8 {
        expected_rgb.extend_from_slice(&[p + 2, p + 1, p]);
    }
    let ppm = std::env::temp_dir().join(format!("eidos-ppm-roundtrip-{}.ppm", std::process::id()));
    write_ppm(WriteDebugImage {
        frame: (&bgr).into(),
        path: &ppm,
    })
    .expect("ppm");
    let loaded = load_ppm(LoadDebugImage::new(&ppm)).expect("load ppm");
    assert_eq!(loaded.planes().pop().expect("plane").data(), &expected_rgb);
    let _ = fs::remove_file(ppm);
}
