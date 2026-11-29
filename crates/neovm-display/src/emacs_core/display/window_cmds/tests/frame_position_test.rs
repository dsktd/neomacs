use super::eval_one_with_frame;

#[test]
fn set_frame_position_validates_native_coordinate_range_like_gnu() {
    assert_eq!(
        eval_one_with_frame(
            r#"(list
                (condition-case err (set-frame-position nil 2147483648 0) (error err))
                (condition-case err (set-frame-position nil 0 -2147483649) (error err))
                (condition-case err (set-frame-position nil 0 1.5) (error err)))"#
        ),
        "OK ((args-out-of-range 2147483648 -2147483648 2147483647) (args-out-of-range -2147483649 -2147483648 2147483647) (wrong-type-argument integerp 1.5))"
    );
}

/// `mouse-drag-line` sizes a dragged divider or mode line from
/// `mouse-absolute-pixel-position` on each motion event; a constant answer
/// made every window edge immovable.
#[test]
fn mouse_absolute_pixel_position_follows_the_pointer() {
    use crate::window::DisplayFrameManagerExt;
    crate::test_utils::init_test_tracing();
    let mut ev = neovm_eval::emacs_core::eval::Context::new(crate::test_utils::unit_runtime());
    let buf = ev.edit.buffers.create_buffer("*scratch*");
    ev.edit.buffers.set_current(buf);
    let id = ev.frame_manager_mut().create_frame("drag", 80, 24, buf);
    ev.frame_manager_mut().get_mut(id).expect("frame").left_pos = 100;
    ev.frame_manager_mut().get_mut(id).expect("frame").top_pos = 20;
    let read = |ev: &mut neovm_eval::emacs_core::eval::Context| {
        let value = ev
            .eval_str("(neomacs-mouse-absolute-pixel-position)")
            .expect("eval");
        neovm_eval::emacs_core::print::print_value(&value)
    };
    ev.command_loop_mut()
        .keyboard
        .set_mouse_pixel_position(Some(id), 3, 5);
    assert_eq!(read(&mut ev), "(103 . 25)");
    ev.command_loop_mut()
        .keyboard
        .set_mouse_pixel_position(Some(id), 40, 9);
    assert_eq!(read(&mut ev), "(140 . 29)");
}
