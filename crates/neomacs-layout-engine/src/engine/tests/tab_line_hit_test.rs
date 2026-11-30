//! A tab line of a window beside another must answer its clicks as tab-line
//! text: GNU's window-resize zones are the dividers and the vertical border,
//! never a header or tab line row.

use super::*;

#[test]
fn tab_line_beside_a_window_resolves_as_tab_line_text() {
    let (mut eval, frame_id, _buf, window) = incr_editing_frame("left\n", 800, 600);
    realize_test_gui_frame(&mut eval, frame_id);
    let stage = eval.buffer_manager_mut().create_buffer("stage");
    eval.frame_manager_mut()
        .split_window(
            frame_id,
            window,
            neovm_core::window::SplitDirection::Horizontal,
            stage,
            None,
            neovm_core::window::SplitPlacement::AfterTarget,
        )
        .expect("stage beside the left window");
    let edges = eval
        .eval_str(
            "(let ((right (get-buffer-window \"stage\")))
               (save-current-buffer
                 (set-buffer \"stage\")
                 (insert \"stage body\\n\")
                 (setq tab-line-format
                       (list (propertize \" one \" 'keymap 'tab-map 'face '(:height 0.9))
                             \" \"
                             (propertize \" two \" 'keymap 'tab-map 'face '(:height 0.9))))
                 (list (window-pixel-left right) (window-pixel-top right))))",
        )
        .unwrap_or_else(|error| panic!("stage window: {error:?}"));
    let edges: Vec<i64> = neovm_value::value::list_to_vec(&edges)
        .unwrap()
        .iter()
        .map(|v| v.as_fixnum().unwrap())
        .collect();
    let mut engine = crate::font::metrics::test_catalog::layout_engine();
    engine.layout_frame_rust(&mut eval, frame_id);
    activate_last_engine_presentation(&mut eval, &mut engine, frame_id);
    let index = engine
        .last_frame_display_state
        .as_ref()
        .expect("sealed presentation")
        .presented_hit_index
        .clone();
    let (left, top) = (edges[0] as f32, edges[1] as f32);
    let mut wrong = Vec::new();
    for dy in [1.0, 5.0, 10.0] {
        for dx in (0..56).step_by(3) {
            let (x, y) = (left + dx as f32 + 0.5, top + dy);
            let hit = index
                .resolve(neomacs_display_protocol::PresentedHitQuery::new(
                    settled_point(index.presentation(), x, y),
                ))
                .expect("current presentation");
            let kind = hit.map(|hit| hit.region().kind());
            let text = hit.and_then(|hit| hit.string_position()).is_some();
            if kind != Some(neomacs_display_protocol::PresentedRegionKind::TabLine) || !text {
                wrong.push((dx, dy, kind));
            }
        }
    }
    assert!(wrong.is_empty(), "(dx, dy, kind) not tab-line text: {wrong:?}");

    // The press names the clicked tab string with its keymap, so the tab's
    // own `down-mouse-1` binding answers instead of `mouse-drag-tab-line`.
    // The stage's text changes under a still presentation (live output).
    use neovm_core::keyboard::{InputEvent, Modifiers, MouseButton};
    eval.eval_str("(save-current-buffer (set-buffer \"stage\") (insert \"more\"))")
        .expect("edit after the frame");
    let mut wrong = Vec::new();
    for dx in [2.0, 20.0, 60.0] {
        let (x, y) = (left + dx, top + 5.0);
        let hit = index
            .resolve(neomacs_display_protocol::PresentedHitQuery::new(settled_point(
                index.presentation(),
                x,
                y,
            )))
            .expect("current presentation");
        eval.command_loop_mut()
            .keyboard
            .pending_input_events
            .push_back(InputEvent::PresentedRegion {
                presentation: index.presentation().get(),
                hit,
                x,
                y,
                target_frame_id: frame_id.0,
            });
        eval.read_char_with_timeout(Some(std::time::Duration::ZERO))
            .unwrap();
        let event = eval
            .handle_read_char_input_event(
                InputEvent::MousePress {
                    button: MouseButton::Left,
                    x,
                    y,
                    modifiers: Modifiers::none(),
                    target_frame_id: frame_id.0,
                },
                neovm_value::system_vocab::input::TtyInputDecoding::KeyboardCodingSystem,
            )
            .unwrap()
            .unwrap();
        eval.set_variable("test-event", event);
        let keymap = eval
            .eval_str(
                "(let* ((posn (car (cdr test-event))) (obj (nth 4 posn)))
                   (prin1-to-string
                    (list (nth 1 posn) obj
                          (and (consp obj) (get-text-property (cdr obj) 'keymap (car obj))))))",
            )
            .unwrap();
        let printed = keymap.as_str_owned().unwrap_or_default();
        if !printed.contains("tab-map") {
            wrong.push((dx, printed));
        }
    }
    assert!(wrong.is_empty(), "(dx, posn area + keymap): {wrong:?}");
}
