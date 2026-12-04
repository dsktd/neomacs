use super::*;

#[test]
fn partial_child_clip_becomes_one_physical_scissor_for_all_render_passes() {
    let clip = RootSurfaceRect::new(10.25, 20.5, 30.25, 40.0).unwrap();
    assert_eq!(child_scissor(clip, 1.5, 200, 200), Some((15, 30, 46, 61)));
}

#[test]
fn child_clip_outside_surface_has_no_renderable_scissor() {
    let clip = RootSurfaceRect::new(300.0, 300.0, 20.0, 20.0).unwrap();
    assert_eq!(child_scissor(clip, 1.0, 200, 200), None);
}

#[test]
fn shadow_scissor_widens_the_clip_by_its_extent_within_the_surface() {
    let clip = RootSurfaceRect::new(10.0, 20.0, 30.0, 40.0).unwrap();
    assert_eq!(
        expanded_scissor(clip, 5.0, 2.0, 200, 200),
        Some((10, 30, 80, 100))
    );
    // Clamped to the surface on every side.
    assert_eq!(
        expanded_scissor(clip, 50.0, 1.0, 100, 100),
        Some((0, 0, 90, 100))
    );
    assert_eq!(
        expanded_scissor(clip, 0.0, 1.0, 200, 200),
        child_scissor(clip, 1.0, 200, 200)
    );
}

#[test]
fn soft_shadow_quad_covers_the_blur_below_the_frame_and_cuts_out_the_frame() {
    let verts = soft_shadow_quad([10.0, 20.0], [100.0, 50.0], 8.0, 20.0, 0.4);
    let xs = verts.map(|v| v.position[0]);
    let ys = verts.map(|v| v.position[1]);
    let min = |a: [f32; 6]| a.iter().copied().fold(f32::INFINITY, f32::min);
    let max = |a: [f32; 6]| a.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let drop = shadow_drop(20.0);
    assert_eq!((min(xs), max(xs)), (-10.0, 130.0));
    assert_eq!((min(ys), max(ys)), (drop, 90.0 + drop));
    // The whole quad lies inside the widened scissor.
    assert!(max(ys) - 70.0 <= shadow_extent(20.0));
    let v = verts[0];
    assert_eq!(v.rect_min, [10.0, 20.0 + drop]);
    assert_eq!(v.color2, [10.0, 20.0, 110.0, 70.0]);
    assert_eq!(v.params, [0.0, 8.0]);
    assert_eq!(v.style_params[2], 20.0);
    assert_eq!(v.color[3], 0.4);
}

#[test]
fn opaque_child_preparation_needs_no_scratch() {
    let child = FrameGlyphBuffer::with_size(96.0, 64.0);
    let size = super::super::SnapshotSize::new(96, 64).unwrap();
    let prepared = PreparedChildFrame::new(&child, 1.0, size, None, None, None).unwrap();
    assert!(matches!(prepared.composition, ChildComposition::Direct));
    // Match the existing draw boundary's normalization of invalid alpha.
    assert!(PreparedChildFrame::new(&child, f32::NAN, size, None, None, None).is_ok());
}

#[test]
fn fractional_child_preparation_refuses_missing_scratch() {
    let mut child = FrameGlyphBuffer::with_size(96.0, 64.0);
    let size = super::super::SnapshotSize::new(96, 64).unwrap();
    assert_eq!(
        PreparedChildFrame::new(&child, 0.5, size, None, None, None).err(),
        Some(ChildPreparationError::MissingPicture)
    );
    child.background_alpha = 0.5;
    assert_eq!(
        PreparedChildFrame::new(&child, 1.0, size, None, None, None).err(),
        Some(ChildPreparationError::MissingPicture)
    );
}
