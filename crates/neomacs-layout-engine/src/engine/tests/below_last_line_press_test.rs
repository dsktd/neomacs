//! A press on the empty body below the last line names the end of the
//! buffer (GNU `buffer_posn_from_coords` walks to ZV), not the window point.

use super::*;

#[test]
fn press_below_the_last_line_names_the_end_of_the_buffer() {
    use neovm_core::keyboard::{InputEvent, Modifiers, MouseButton};
    let text = "first line\nsecond line\nlast";
    let (mut eval, frame_id, _buf, _window) = incr_editing_frame(text, 800, 600);
    realize_test_gui_frame(&mut eval, frame_id);
    eval.eval_str("(goto-char 3)").expect("point mid first line");
    let mut engine = crate::font::metrics::test_catalog::layout_engine();
    engine.layout_frame_rust(&mut eval, frame_id);
    activate_last_engine_presentation(&mut eval, &mut engine, frame_id);
    let index = engine
        .last_frame_display_state
        .as_ref()
        .expect("sealed presentation")
        .presented_hit_index
        .clone();
    let (x, y) = (40.0_f32, 300.0_f32);
    let hit = index
        .resolve(neomacs_display_protocol::PresentedHitQuery::new(settled_point(
            index.presentation(),
            x,
            y,
        )))
        .expect("current presentation");
    assert!(
        hit.is_some_and(|hit| hit.text_position().is_none()),
        "the pixel is body without text: {hit:?}"
    );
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
    let event = neovm_value::value::list_to_vec(&event).unwrap();
    let posn = neovm_value::value::list_to_vec(&event[1]).unwrap();
    assert_eq!(posn[5].as_fixnum(), Some(text.chars().count() as i64 + 1));
}
