//! A click's buffer position must not depend on whether the presented hit
//! index or the `posn-at-x-y` walk answers it, across invisible text.

use super::*;

#[test]
fn presented_hits_agree_with_posn_at_x_y_across_invisible_text() {
    let text = "head one\nHIDDEN-1\nHIDDEN-2\nHIDDEN-3\n  shown one\nmid HIDDEN tail\nlast\n";
    let (mut eval, frame_id, _buf, _window) = incr_editing_frame(text, 800, 600);
    realize_test_gui_frame(&mut eval, frame_id);
    eval.eval_str(
        "(progn
           (put-text-property 10 37 'invisible t)
           (save-excursion (goto-char (point-min)) (search-forward \"mid \")
             (put-text-property (point) (+ (point) 7) 'invisible t))
           (set (make-local-variable (quote line-prefix)) \"   \")
           (overlay-put (make-overlay 65 65) 'before-string \"BEFORE\\nSTRING\")
           (overlay-put (make-overlay 70 70) 'before-string \"XY\")
           (mapcar (lambda (p)
                     (overlay-put (make-overlay p p) 'before-string
                                  (propertize \" \" 'display '(space :width (32)))))
                   '(1 49 65))
           (set (make-local-variable 'header-line-format) \"header\")
           (put-text-property 50 52 'face '(:height 1.8)))",
    )
    .expect("invisible text");
    let mut engine = crate::font::metrics::test_catalog::layout_engine();
    engine.layout_frame_rust(&mut eval, frame_id);
    activate_last_engine_presentation(&mut eval, &mut engine, frame_id);
    let index = engine
        .last_frame_display_state
        .as_ref()
        .expect("sealed presentation")
        .presented_hit_index
        .clone();
    let mut mismatches = Vec::new();
    for y in (0..160).step_by(4) {
        for x in (0..400).step_by(6) {
            let Some(hit) = index
                .resolve(neomacs_display_protocol::PresentedHitQuery::new(
                    settled_point(index.presentation(), x as f32 + 0.5, y as f32 + 0.5),
                ))
                .expect("current presentation")
                .and_then(|hit| hit.text_position())
            else {
                continue;
            };
            let walked = eval
                .eval_str(&format!("(nth 5 (posn-at-x-y {x} {y} (selected-frame)))"))
                .expect("posn-at-x-y");
            if walked.as_fixnum() != Some(hit.buffer_position()) {
                mismatches.push((x, y, hit.buffer_position(), walked.as_fixnum()));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "(x, y, presented, walked): {mismatches:?}"
    );
}

/// Taller rows (a bigger face) among plain ones, under a
/// header line, in a window scrolled to the end of its buffer: the click at a
/// row must name that row's text on both paths.
#[test]
fn presented_hits_agree_with_posn_at_x_y_below_taller_rows() {
    let mut text = String::new();
    for i in 0..60 {
        text.push_str(&format!("line {i:02} some words here\n"));
    }
    let (mut eval, frame_id, _buf, _window) = incr_editing_frame(&text, 800, 600);
    realize_test_gui_frame(&mut eval, frame_id);
    eval.eval_str(
        "(progn
           (set (make-local-variable 'header-line-format) \"header\")
           (mapcar (lambda (n)
                     (save-excursion
                       (goto-char (point-min)) (forward-line n)
                       (put-text-property (point) (+ (point) 4) 'face '(:height 1.7))))
                   '(20 25 30 35 40 45))
           (set-window-start (selected-window)
                             (save-excursion (goto-char (point-min)) (forward-line 18) (point)))
           (goto-char (point-max)))",
    )
    .expect("taller rows");
    let mut engine = crate::font::metrics::test_catalog::layout_engine();
    engine.layout_frame_rust(&mut eval, frame_id);
    activate_last_engine_presentation(&mut eval, &mut engine, frame_id);
    let index = engine
        .last_frame_display_state
        .as_ref()
        .expect("sealed presentation")
        .presented_hit_index
        .clone();
    let mut mismatches = Vec::new();
    for y in (0..560).step_by(5) {
        for x in [5, 60, 150] {
            let Some(hit) = index
                .resolve(neomacs_display_protocol::PresentedHitQuery::new(
                    settled_point(index.presentation(), x as f32 + 0.5, y as f32 + 0.5),
                ))
                .expect("current presentation")
                .and_then(|hit| hit.text_position())
            else {
                continue;
            };
            let walked = eval
                .eval_str(&format!("(nth 5 (posn-at-x-y {x} {y} (selected-frame)))"))
                .expect("posn-at-x-y");
            if walked.as_fixnum() != Some(hit.buffer_position()) {
                mismatches.push((x, y, hit.buffer_position(), walked.as_fixnum()));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "(x, y, presented, walked): {mismatches:?}"
    );
}
