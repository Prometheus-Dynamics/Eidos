use super::*;

#[test]
fn clear_does_not_drop_capacity() {
    let mut scratch = Scratch::new();
    scratch.reserve_bytes(128);
    let capacity = scratch.capacity_bytes();

    scratch.clear();

    assert_eq!(scratch.live_bytes(), 0);
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn temporary_scope_reuses_capacity_and_clears_live_buffers() {
    let mut scratch = Scratch::new();
    let returned = scratch.with_temporary_scope(|scope| {
        scope.named_bytes("tmp", 32)[0] = 9;
        scope.named_u32s("labels", 4)[0] = 11;
        assert!(scope.live_bytes() > 0);
        42
    });
    let capacity = scratch.capacity_bytes();

    assert_eq!(returned, 42);
    assert_eq!(scratch.live_bytes(), 0);
    assert!(capacity >= 48);

    scratch.with_temporary_scope(|scope| {
        assert_eq!(scope.live_bytes(), 0);
        scope.named_bytes("tmp", 8);
        scope.named_u32s("labels", 1);
    });

    assert_eq!(scratch.live_bytes(), 0);
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn buffers_reuse_capacity_when_size_shrinks() {
    let mut scratch = Scratch::new();
    scratch.row_buffer(64);
    let capacity = scratch.capacity_bytes();
    scratch.row_buffer(8);

    assert_eq!(scratch.row_buffer(8).len(), 8);
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn diagnostics_track_growth_and_named_regions() {
    let mut scratch = Scratch::new();
    scratch.named_bytes("labels", 32);
    scratch.index_buffer(4);

    let diagnostics = scratch.diagnostics();
    assert_eq!(diagnostics.named_regions, 1);
    assert_eq!(diagnostics.named_region_details.len(), 1);
    assert_eq!(diagnostics.named_region_details[0].name, "labels");
    assert_eq!(diagnostics.named_region_details[0].element_type, "u8");
    assert_eq!(diagnostics.named_region_details[0].live_bytes, 32);
    assert!(diagnostics.named_region_details[0].capacity_bytes >= 32);
    assert!(diagnostics.growth_events >= 1);
    assert!(diagnostics.peak_capacity_bytes >= diagnostics.capacity_bytes);
}

#[test]
fn diagnostics_report_named_regions_sorted_by_capacity() {
    let mut scratch = Scratch::new();
    scratch.named_bytes("small-u8", 8);
    scratch.named_u32s("large-u32", 8);
    {
        let mut queue = scratch.named_u32_deque("queue");
        queue.push_back(1);
    }

    let diagnostics = scratch.diagnostics();
    let details = diagnostics.named_region_details;
    assert_eq!(details.len(), 3);
    assert_eq!(details[0].name, "large-u32");
    assert_eq!(details[0].element_type, "u32");
    assert_eq!(details[0].live_bytes, 32);
    assert!(details[0].capacity_bytes >= 32);
    assert!(details[0].capacity_bytes >= details[1].capacity_bytes);
    assert!(details[1].capacity_bytes >= details[2].capacity_bytes);
    assert!(details.iter().any(|detail| {
        detail.name == "queue" && detail.element_type == "u32-deque" && detail.live_bytes == 4
    }));
}

#[test]
fn typed_named_regions_are_reused() {
    let mut scratch = Scratch::new();
    scratch.named_u16s("scores", 16);
    scratch.named_u32s("labels", 16);
    let capacity = scratch.capacity_bytes();
    scratch.clear();
    scratch.named_u16s("scores", 4);
    scratch.named_u32s("labels", 4);

    assert_eq!(scratch.capacity_bytes(), capacity);
    assert_eq!(scratch.diagnostics().named_regions, 2);
}

#[test]
fn named_bitset_frame_provides_row_access_and_fast_clear_fill() {
    let mut scratch = Scratch::new();
    {
        let mut frame = scratch.named_bitset_frame("visited", 10, 3);
        assert_eq!(frame.width(), 10);
        assert_eq!(frame.height(), 3);
        assert_eq!(frame.stride_bytes(), 2);
        assert_eq!(frame.data().len(), 6);
        assert_eq!(frame.get(0, 0), Some(false));
        assert!(frame.set(0, 0, true));
        assert!(frame.set(9, 2, true));
        assert_eq!(frame.get(0, 0), Some(true));
        assert_eq!(frame.get(9, 2), Some(true));
        assert_eq!(frame.get(10, 2), None);
        assert_eq!(frame.row(2), Some(&[0, 0b0000_0010][..]));

        frame.clear();
        assert!(frame.data().iter().all(|byte| *byte == 0));

        frame.fill();
        assert_eq!(frame.row(0), Some(&[u8::MAX, 0b0000_0011][..]));
        assert_eq!(frame.row(1), Some(&[u8::MAX, 0b0000_0011][..]));
        assert!(frame.set_row_range(2, 2, 8));
        assert_eq!(frame.row(2), Some(&[u8::MAX, 0b0000_0011][..]));
        frame.clear();
        assert!(frame.set_row_range(1, 2, 8));
        assert_eq!(frame.row(1), Some(&[0b1111_1100, 0b0000_0001][..]));
        assert!(!frame.set_row_range(1, 8, 2));
    }
    let capacity = scratch.capacity_bytes();

    {
        let mut frame = scratch.named_bitset_frame("visited", 5, 2);
        frame.clear();
        assert_eq!(frame.data(), &[0, 0]);
    }
    assert_eq!(scratch.capacity_bytes(), capacity);
    assert_eq!(scratch.diagnostics().named_regions, 1);
}

#[test]
fn bitset_frame_row_occupancy_ignores_tail_bits() {
    let mut scratch = Scratch::new();
    let mut frame = scratch.named_bitset_frame("occupancy", 10, 4);
    assert!(!frame.row_has_any_set(0));
    assert!(!frame.row_all_set(0));
    assert_eq!(frame.row_first_set(0), None);

    assert!(frame.set(5, 1, true));
    assert!(frame.row_has_any_set(1));
    assert!(!frame.row_all_set(1));
    assert_eq!(frame.row_first_set(1), Some(5));

    frame.fill();
    assert!(frame.row_has_any_set(2));
    assert!(frame.row_all_set(2));
    assert_eq!(frame.row_first_set(2), Some(0));

    frame.clear();
    frame.row_mut(3).expect("row")[1] = 0b1111_1100;
    assert!(!frame.row_has_any_set(3));
    assert!(!frame.row_all_set(3));
    assert_eq!(frame.row_first_set(3), None);
    assert!(!frame.row_has_any_set(4));
    assert!(!frame.row_all_set(4));
    assert_eq!(frame.row_first_set(4), None);
}

#[test]
fn bitset_frame_row_occupancy_handles_vector_tail_widths() {
    crate::accel::conform_scalar(&["eidos.scratch.bitset_row_scan"], || {
        for width in [0usize, 1, 7, 8, 9, 15, 16, 17, 63, 64, 65, 127, 128, 129] {
            let mut scratch = Scratch::new();
            let mut frame = scratch.named_bitset_frame("occupancy", width, 3);

            assert!(!frame.row_has_any_set(0), "empty any width {width}");
            assert!(!frame.row_all_set(0), "empty all width {width}");
            assert_eq!(frame.row_first_set(0), None, "empty first width {width}");

            if width == 0 {
                continue;
            }

            let first = width / 2;
            assert!(frame.set(first, 1, true));
            assert!(frame.row_has_any_set(1), "single any width {width}");
            assert_eq!(frame.row_all_set(1), width == 1, "single all width {width}");
            assert_eq!(
                frame.row_first_set(1),
                Some(first),
                "single first width {width}"
            );

            frame.fill();
            assert!(frame.row_has_any_set(2), "filled any width {width}");
            assert!(frame.row_all_set(2), "filled all width {width}");
            assert_eq!(
                frame.row_first_set(2),
                Some(0),
                "filled first width {width}"
            );

            if width & 7 != 0 {
                frame.clear();
                let row = frame.row_mut(0).expect("tail row");
                let tail_index = row.len() - 1;
                row[tail_index] |= !test_bitset_tail_mask(width);
                assert!(
                    !frame.row_has_any_set(0),
                    "tail garbage should not count as foreground width {width}"
                );
                assert!(
                    !frame.row_all_set(0),
                    "tail garbage should not count as all-set width {width}"
                );
                assert_eq!(
                    frame.row_first_set(0),
                    None,
                    "tail garbage should not produce first-set width {width}"
                );
            }
        }
    });
}

fn test_bitset_tail_mask(width: usize) -> u8 {
    let bits = width & 7;
    if bits == 0 {
        u8::MAX
    } else {
        (1u8 << bits) - 1
    }
}

#[test]
fn named_label_buffer_uses_u16_until_label_range_requires_u32() {
    let mut scratch = Scratch::new();
    {
        let mut labels = scratch.named_label_buffer("components", 8, u16::MAX as u32);
        assert_eq!(labels.len(), 8);
        assert_eq!(labels.storage_bits(), 16);
        assert_eq!(labels.bytes(), 16);
        assert!(labels.fill(7));
        assert_eq!(labels.get(3), Some(7));
        assert!(labels.set(3, u16::MAX as u32));
        assert_eq!(labels.get(3), Some(u16::MAX as u32));
        assert!(!labels.set(3, u16::MAX as u32 + 1));
        assert!(labels.as_u16_mut().is_some());
        assert!(labels.as_u32_mut().is_none());
    }
    let u16_capacity = scratch.capacity_bytes();

    {
        let mut labels = scratch.named_label_buffer("components", 4, u16::MAX as u32 + 1);
        assert_eq!(labels.len(), 4);
        assert_eq!(labels.storage_bits(), 32);
        assert_eq!(labels.bytes(), 16);
        assert!(labels.fill(u16::MAX as u32 + 1));
        assert_eq!(labels.get(2), Some(u16::MAX as u32 + 1));
        assert!(labels.set(2, u32::MAX));
        assert_eq!(labels.get(2), Some(u32::MAX));
        assert!(labels.as_u16_mut().is_none());
        assert!(labels.as_u32_mut().is_some());
    }

    assert!(scratch.capacity_bytes() >= u16_capacity);
    assert_eq!(scratch.diagnostics().named_regions, 2);
}

#[test]
fn named_histogram_and_map_helpers_use_semantic_regions() {
    let mut scratch = Scratch::new();
    {
        let histogram = scratch.named_u32_histogram("otsu", 256);
        assert_eq!(histogram.len(), 256);
        histogram[7] = 3;
    }
    {
        let histogram = scratch.named_u32_histogram("otsu", 256);
        assert_eq!(histogram[7], 0);
    }
    {
        let map = scratch.named_u32_map("labels", 5);
        assert_eq!(map, &[0, 0, 0, 0, 0]);
        map[2] = 11;
    }

    let diagnostics = scratch.diagnostics();
    assert_eq!(diagnostics.named_regions, 2);
    assert!(diagnostics.named_region_details.iter().any(|detail| {
        detail.name == "otsu-histogram-u32"
            && detail.element_type == "u32"
            && detail.live_bytes == 256 * std::mem::size_of::<u32>()
    }));
    assert!(diagnostics.named_region_details.iter().any(|detail| {
        detail.name == "labels-map-u32"
            && detail.element_type == "u32"
            && detail.live_bytes == 5 * std::mem::size_of::<u32>()
    }));
}

#[test]
fn named_row_runs_reuse_capacity_and_use_half_open_spans() {
    let mut scratch = Scratch::new();
    {
        let runs = scratch.named_row_runs("components");
        runs.push(RowRun::new(2, 4, 9).expect("run"));
        runs.push(RowRun::new(3, 0, 0).expect("empty run"));
        assert_eq!(runs[0].len(), 5);
        assert!(!runs[0].is_empty());
        assert!(runs[0].contains_x(4));
        assert!(runs[0].contains_x(8));
        assert!(!runs[0].contains_x(9));
        assert!(runs[1].is_empty());
        assert!(RowRun::new(1, 5, 4).is_none());
    }
    let capacity = scratch.capacity_bytes();
    assert_eq!(scratch.live_bytes(), 2 * std::mem::size_of::<RowRun>());

    scratch.clear();

    assert_eq!(scratch.live_bytes(), 0);
    assert_eq!(scratch.capacity_bytes(), capacity);
    {
        let runs = scratch.named_row_runs("components");
        assert!(runs.is_empty());
        runs.push(RowRun::new(7, 1, 2).expect("run"));
    }
    assert_eq!(scratch.diagnostics().named_regions, 1);
}

#[test]
fn named_u32_deque_reuses_compact_index_queue_storage() {
    let mut scratch = Scratch::new();
    {
        let mut queue = scratch.named_u32_deque("frontier");
        assert!(queue.is_empty());
        queue.push_back(2);
        queue.push_back(3);
        queue.push_front(1);
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.pop_front(), Some(1));
        assert_eq!(queue.pop_back(), Some(3));
        assert_eq!(queue.pop_front(), Some(2));
        assert_eq!(queue.pop_front(), None);
        queue.push_back(u32::MAX);
    }
    let capacity = scratch.capacity_bytes();
    assert_eq!(scratch.live_bytes(), std::mem::size_of::<u32>());

    scratch.clear();

    assert_eq!(scratch.live_bytes(), 0);
    assert_eq!(scratch.capacity_bytes(), capacity);
    {
        let mut queue = scratch.named_u32_deque("frontier");
        assert!(queue.is_empty());
        assert!(queue.capacity() >= 1);
        queue.push_back(9);
        assert_eq!(queue.pop_front(), Some(9));
    }
    assert_eq!(scratch.diagnostics().named_regions, 1);
}

#[test]
fn active_frontier_reuses_compact_index_queue_storage() {
    let mut scratch = Scratch::new();
    {
        let mut frontier = scratch.active_frontier_u32("zhang-suen-frontier");
        assert!(frontier.is_empty());
        frontier.push_pixel_index(4);
        frontier.push_pixel_index(8);
        frontier.push_priority_pixel_index(2);
        assert_eq!(frontier.len(), 3);
        assert_eq!(frontier.pop_pixel_index(), Some(2));
        assert_eq!(frontier.pop_back_pixel_index(), Some(8));
        assert_eq!(frontier.pop_pixel_index(), Some(4));
        assert_eq!(frontier.pop_pixel_index(), None);
        frontier.push_pixel_index(16);
    }
    let capacity = scratch.capacity_bytes();
    assert_eq!(scratch.live_bytes(), std::mem::size_of::<u32>());

    scratch.clear();

    assert_eq!(scratch.live_bytes(), 0);
    assert_eq!(scratch.capacity_bytes(), capacity);
    {
        let mut frontier = scratch.active_frontier_u32("zhang-suen-frontier");
        assert!(frontier.is_empty());
        assert!(frontier.capacity() >= 1);
        frontier.push_pixel_index(32);
        assert_eq!(frontier.pop_pixel_index(), Some(32));
    }
    assert_eq!(scratch.diagnostics().named_regions, 1);
}

#[test]
fn named_generation_marks_avoid_clearing_between_passes() {
    let mut scratch = Scratch::new();
    {
        let mut marks = scratch.named_generation_marks("visited", 8);
        assert_eq!(marks.generation(), 1);
        assert_eq!(marks.len(), 8);
        assert!(!marks.is_marked(3));
        assert!(marks.mark(3));
        assert!(marks.is_marked(3));
        assert!(marks.unmark(3));
        assert!(!marks.is_marked(3));
        assert!(!marks.mark(8));
    }
    let capacity = scratch.capacity_bytes();

    {
        let mut marks = scratch.named_generation_marks("visited", 8);
        assert_eq!(marks.generation(), 2);
        assert!(!marks.is_marked(3));
        assert!(marks.mark(4));
        assert!(marks.is_marked(4));
    }

    assert_eq!(scratch.capacity_bytes(), capacity);
    assert_eq!(scratch.diagnostics().named_regions, 1);

    scratch.clear();
    {
        let marks = scratch.named_generation_marks("visited", 4);
        assert_eq!(marks.generation(), 1);
        assert_eq!(marks.len(), 4);
        assert!(!marks.is_marked(4));
    }
}

#[test]
fn additional_typed_regions_are_reused_and_cleared() {
    let mut scratch = Scratch::new();
    scratch.named_i32s("grad_x", 8).copy_from_slice(&[1; 8]);
    scratch.named_i64s("starts", 4).copy_from_slice(&[2; 4]);
    scratch.named_f32s("weights", 4).copy_from_slice(&[0.5; 4]);
    let capacity = scratch.capacity_bytes();

    scratch.clear();

    assert_eq!(scratch.capacity_bytes(), capacity);
    assert_eq!(scratch.named_i32s("grad_x", 2), &[0, 0]);
    assert_eq!(scratch.named_i64s("starts", 2), &[0, 0]);
    assert_eq!(scratch.named_f32s("weights", 2), &[0.0, 0.0]);
}

#[test]
fn l2_distance_work_buffers_share_reusable_regions() {
    let mut scratch = Scratch::new();
    {
        let (horizontal, row_output, row_input, envelope, starts) =
            scratch.l2_distance_work_buffers("l2", 8, 4);
        assert_eq!(horizontal.len(), 8);
        assert_eq!(row_output.len(), 4);
        assert_eq!(row_input.len(), 4);
        assert_eq!(envelope.len(), 4);
        assert_eq!(starts.len(), 5);
        horizontal[0] = 7;
        row_output[0] = 3;
        row_input[0] = 2;
        envelope[0] = 1;
        starts[0] = -1;
    }
    let capacity = scratch.capacity_bytes();

    scratch.clear();

    assert_eq!(scratch.capacity_bytes(), capacity);
    {
        let (horizontal, row_output, row_input, envelope, starts) =
            scratch.l2_distance_work_buffers("l2", 4, 2);
        assert_eq!(horizontal, &[0, 0, 0, 0]);
        assert_eq!(row_output, &[0, 0]);
        assert_eq!(row_input, &[0, 0]);
        assert_eq!(envelope, &[0, 0]);
        assert_eq!(starts, &[0, 0, 0]);
    }
}

#[test]
fn l2_distance_work_buffers_avoid_large_over_reservation() {
    let mut scratch = Scratch::new();
    let pixels = 1920 * 1080;
    let work_len = 1920;
    scratch.l2_distance_work_buffers("l2", pixels, work_len);

    let expected_live_bytes = pixels
        + work_len * std::mem::size_of::<u16>()
        + work_len * std::mem::size_of::<u32>()
        + work_len * std::mem::size_of::<usize>()
        + (work_len + 1) * std::mem::size_of::<i64>();

    assert!(scratch.capacity_bytes() <= expected_live_bytes + 64 * 1024);
}

#[test]
fn l2_row_work_buffers_skip_horizontal_region() {
    let mut scratch = Scratch::new();
    let pixels = 1920 * 1080;
    let work_len = 1920;
    scratch.l2_row_work_buffers("l2", work_len);

    let expected_live_bytes = work_len * std::mem::size_of::<u16>()
        + work_len * std::mem::size_of::<u32>()
        + work_len * std::mem::size_of::<usize>()
        + (work_len + 1) * std::mem::size_of::<i64>();

    assert!(scratch.capacity_bytes() < pixels);
    assert!(scratch.capacity_bytes() <= expected_live_bytes + 64 * 1024);
}

#[test]
fn local_threshold_buffers_share_reusable_regions() {
    let mut scratch = Scratch::new();
    {
        let (values, sums, squared_sums) = scratch.local_threshold_buffers(6, 12);
        assert_eq!(values.len(), 6);
        assert_eq!(sums.len(), 12);
        assert_eq!(squared_sums.len(), 12);
        values[0] = 7;
        sums[0] = 11;
        squared_sums[0] = 13;
    }
    let capacity = scratch.capacity_bytes();

    scratch.clear();

    assert_eq!(scratch.capacity_bytes(), capacity);
    {
        let (values, sums, squared_sums) = scratch.local_threshold_buffers(3, 4);
        assert_eq!(values, &[0, 0, 0]);
        assert_eq!(sums, &[0, 0, 0, 0]);
        assert_eq!(squared_sums, &[0, 0, 0, 0]);
    }
}

#[test]
fn local_threshold_radius3_luma_ring_tracks_columns_and_rows() {
    let mut scratch = Scratch::new();
    {
        let (sums, squared_sums, ring, tags) =
            scratch.local_threshold_radius3_buffers_with_luma_ring(8, 7);
        assert_eq!(sums.len(), 8);
        assert_eq!(squared_sums.len(), 8);
        assert_eq!(ring.len(), 56);
        assert_eq!(tags, &[usize::MAX; 7]);
        sums[0] = 3;
        squared_sums[0] = 9;
        ring[0] = 11;
        tags[0] = 4;
    }

    scratch.clear();

    let (sums, squared_sums, ring, tags) =
        scratch.local_threshold_radius3_buffers_with_luma_ring(4, 3);
    assert_eq!(sums, &[0, 0, 0, 0]);
    assert_eq!(squared_sums, &[0, 0, 0, 0]);
    assert_eq!(ring, &[0; 12]);
    assert_eq!(tags, &[usize::MAX; 3]);
}

#[test]
fn named_bytes_and_stack_buffer_reuses_disjoint_regions() {
    let mut scratch = Scratch::new();
    {
        let (visited, queue) = scratch.named_bytes_and_stack_buffer("visited", 8);
        visited[0] = 1;
        queue.push(3);
        queue.push(5);
    }
    let capacity = scratch.capacity_bytes();

    let (visited, queue) = scratch.named_bytes_and_stack_buffer("visited", 4);
    visited.fill(0);

    assert_eq!(visited, &[0, 0, 0, 0]);
    assert!(queue.is_empty());
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn named_bytes_and_u32_stack_buffer_tracks_compact_index_queue() {
    let mut scratch = Scratch::new();
    {
        let (visited, queue) = scratch.named_bytes_and_u32_stack_buffer("visited", 8);
        visited[0] = 1;
        queue.push(3);
        queue.push(5);
    }
    let capacity = scratch.capacity_bytes();

    let (visited, queue) = scratch.named_bytes_and_u32_stack_buffer("visited", 4);
    visited.fill(0);

    assert_eq!(visited, &[0, 0, 0, 0]);
    assert!(queue.is_empty());
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn named_bytes_and_u16_stack_buffer_tracks_compact_index_queue() {
    let mut scratch = Scratch::new();
    {
        let (visited, queue) = scratch.named_bytes_and_u16_stack_buffer("visited", 8);
        visited[0] = 1;
        queue.push(3);
        queue.push(5);
    }
    let capacity = scratch.capacity_bytes();

    let (visited, queue) = scratch.named_bytes_and_u16_stack_buffer("visited", 4);
    visited.fill(0);

    assert_eq!(visited, &[0, 0, 0, 0]);
    assert!(queue.is_empty());
    assert_eq!(scratch.capacity_bytes(), capacity);
}

#[test]
fn row_ring_is_owned_scratch_storage() {
    let mut owner = OperationScratch::new();
    let ring = owner
        .scratch_mut()
        .row_ring(RowRingSpec { rows: 3, width: 5 });

    assert_eq!(ring.len(), 15);
}

#[test]
fn named_u8_row_ring_with_tags_reuses_capacity_and_invalidates_tags() {
    let mut scratch = Scratch::new();
    {
        let (ring, tags) =
            scratch.named_u8_row_ring_with_tags("packed-luma", RowRingSpec { rows: 3, width: 5 });
        assert_eq!(ring.len(), 15);
        assert_eq!(tags, &[usize::MAX; 3]);
        ring[0] = 17;
        tags[0] = 9;
    }
    let capacity = scratch.capacity_bytes();

    {
        let (ring, tags) =
            scratch.named_u8_row_ring_with_tags("packed-luma", RowRingSpec { rows: 3, width: 5 });
        assert_eq!(ring.len(), 15);
        assert_eq!(tags, &[usize::MAX; 3]);
    }

    assert_eq!(scratch.capacity_bytes(), capacity);
    assert_eq!(scratch.diagnostics().named_regions, 2);
}

#[test]
fn named_method_helpers_share_standard_regions() {
    let mut scratch = Scratch::new();
    assert_eq!(scratch.integral_rows_u32(3, 4).len(), 12);
    assert_eq!(scratch.label_image_u32(5, 2).len(), 10);
    assert_eq!(scratch.queue_usize(7).len(), 7);
    assert_eq!(scratch.flood_fill_queue_usize(8).len(), 8);
    assert_eq!(scratch.union_find_parents_usize(6).len(), 6);
    assert_eq!(scratch.union_find_ranks_u8(6).len(), 6);
    assert_eq!(scratch.graph_edges_usize(6).len(), 6);
    assert_eq!(scratch.graph_search_frontier_usize(5).len(), 5);
    assert!(
        scratch
            .active_frontier_u32("__active_frontier_u32")
            .is_empty()
    );
    assert_eq!(
        scratch
            .sliding_row_cache_u8(RowRingSpec { rows: 2, width: 7 })
            .len(),
        14
    );
    assert_eq!(
        scratch
            .pyramid_u8(PyramidSpec {
                base_width: 8,
                base_height: 4,
                levels: 3,
            })
            .len(),
        42
    );
}

#[test]
fn scratch_request_reports_size_and_overflow_without_allocating() {
    let scratch = Scratch::new();
    let request = scratch
        .request::<u32>("eidos-mask", "labels", 16)
        .expect("request");
    assert_eq!(request.owner, "eidos-mask");
    assert_eq!(request.name, "labels");
    assert_eq!(request.elements, 16);
    assert_eq!(request.bytes, 64);
    assert_eq!(request.alignment_bytes, std::mem::align_of::<u32>());

    let aligned =
        ScratchRequest::new_aligned::<u8>("eidos-filter", "row", 16, 32).expect("aligned request");
    assert_eq!(aligned.alignment_bytes, 32);

    let err = scratch
        .request::<u64>("eidos-mask", "too_large", usize::MAX)
        .expect_err("overflow");
    assert!(matches!(err, ScratchRequestError::SizeOverflow { .. }));
}

#[test]
fn checked_reservation_reports_capacity_limit_and_allows_growth() {
    let mut scratch = Scratch::new();
    let err = scratch
        .try_reserve_bytes(128, Some(64))
        .expect_err("capacity limit");
    assert!(matches!(
        err,
        ScratchRequestError::CapacityLimitExceeded { .. }
    ));

    assert_eq!(
        scratch
            .try_reserve_bytes(32, Some(64))
            .expect("within cap")
            .len(),
        32
    );
}

#[test]
fn checked_named_reservations_enforce_capacity_budget() {
    let mut scratch = Scratch::new();
    scratch.named_bytes("existing", 16);
    let capacity = scratch.capacity_bytes();

    let err = scratch
        .try_named_bytes("large", 128, Some(capacity + 64))
        .expect_err("named byte cap");
    assert!(matches!(
        err,
        ScratchRequestError::CapacityLimitExceeded { .. }
    ));
    assert_eq!(scratch.diagnostics().named_regions, 1);

    assert_eq!(
        scratch
            .try_named_bytes("small", 16, Some(capacity + 32))
            .expect("byte within cap")
            .len(),
        16
    );

    let err = scratch
        .try_named_u32s("u32-large", 128, Some(scratch.capacity_bytes() + 64))
        .expect_err("named u32 cap");
    assert!(matches!(
        err,
        ScratchRequestError::CapacityLimitExceeded { .. }
    ));

    assert_eq!(
        scratch
            .try_named_u32s("u32-small", 4, Some(scratch.capacity_bytes() + 16))
            .expect("u32 within cap")
            .len(),
        4
    );
}

#[test]
fn reset_diagnostics_reports_previous_lifecycle_and_keeps_capacity() {
    let mut scratch = Scratch::new();
    scratch.named_bytes("tmp", 32);
    let before = scratch.diagnostics();
    assert!(before.growth_events > 0);

    let previous = scratch.reset_diagnostics();

    assert_eq!(previous, before);
    assert_eq!(scratch.diagnostics().growth_events, 0);
    assert_eq!(scratch.capacity_bytes(), before.capacity_bytes);
}
