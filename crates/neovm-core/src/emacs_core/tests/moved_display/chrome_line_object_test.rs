//! A header-line click carries `(STRING . CHARPOS)` in its OBJECT slot, as
//! GNU's `make_lispy_position` fills it from `mode_line_string`, so a
//! `keymap` property on the header line can answer the click.

use neovm_eval::emacs_core::eval::Context;
use neovm_value::value::Value;

fn header_posn(ev: &mut Context, col: i64) -> Value {
    let window = ev
        .eval_str(
            "(progn (setq header-line-format \
               (list \"ab\" (propertize \"tab\" 'keymap 'tab-map))) \
             (selected-window))",
        )
        .expect("set header line");
    let posn = Value::list(vec![
        window,
        Value::symbol("header-line"),
        Value::cons(Value::fixnum(col * 8), Value::fixnum(4)),
        Value::fixnum(0),
        Value::NIL,
        Value::NIL,
        Value::cons(Value::fixnum(col), Value::fixnum(-1)),
        Value::NIL,
        Value::cons(Value::fixnum(0), Value::fixnum(4)),
        Value::cons(Value::fixnum(8), Value::fixnum(16)),
    ]);
    ev.with_chrome_line_object(posn)
}

#[test]
fn header_line_click_names_the_clicked_string() {
    let mut ev = neovm_display::test_support::authority::mode_line_flow_context_for_test(
        crate::test_utils::new_context,
    );
    let posn = header_posn(&mut ev, 3);
    ev.set_variable("test-posn", posn);
    let got = ev.eval_str(
        "(let ((obj (nth 4 test-posn))) \
           (equal (list (substring-no-properties (car obj)) (cdr obj) \
                        (get-text-property (cdr obj) 'keymap (car obj))) \
                  '(\"abtab\" 3 tab-map)))",
    );
    assert!(
        !got.expect("posn-object").is_nil(),
        "OBJECT is (\"abtab\" . 3) with the keymap"
    );
}

#[test]
fn header_line_click_past_the_end_has_no_object() {
    let mut ev = neovm_display::test_support::authority::mode_line_flow_context_for_test(
        crate::test_utils::new_context,
    );
    let posn = header_posn(&mut ev, 40);
    ev.set_variable("test-posn", posn);
    let got = ev.eval_str("(nth 4 test-posn)");
    assert!(got.expect("posn-object").is_nil());
}

#[test]
fn gui_header_line_click_counts_columns_from_x() {
    let mut ev = neovm_display::test_support::authority::mode_line_flow_context_for_test(
        crate::test_utils::new_context,
    );
    let mut slots = neovm_value::value::list_to_vec(&header_posn(&mut ev, 0)).unwrap();
    // The presented-geometry posn has no column: only X.
    slots[4] = Value::NIL;
    slots[6] = Value::NIL;
    let width = ev
        .eval_str("(frame-char-width)")
        .unwrap()
        .as_fixnum()
        .unwrap();
    slots[2] = Value::cons(Value::fixnum(3 * width + width / 2), Value::fixnum(4));
    let posn = ev.with_chrome_line_object(Value::list(slots));
    ev.set_variable("test-posn", posn);
    let got = ev.eval_str("(cdr (nth 4 test-posn))").unwrap();
    assert_eq!(got.as_fixnum(), Some(3));
}
