//! Inputs that crashed the emulator before.

mod common;

use common::TerminalTestCase;

#[test]
fn dcs_with_multibyte_text() {
    TerminalTestCase::with_terminal_sized(80, 24).enter_string("\u{1b}P+qa漢\u{1b}\\");
}

#[test]
fn wide_char_over_combining_mark_then_resize() {
    TerminalTestCase::with_terminal_sized(3, 2)
        .enter_string("\t\u{301}\r😀?69h")
        .resize(6, 4);
}

#[test]
fn huge_image_size_is_ignored() {
    TerminalTestCase::with_terminal_sized(80, 24).enter_string(
        "\u{1b}]1337;File=inline=1;width=800px;height=2000000px;preserveAspectRatio=0:iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAAC0lEQVR4nGNgAAIAAAUAAXpeqz8AAAAASUVORK5CYII=\u{7}",
    );
}

#[test]
fn color_commands_with_multibyte_text() {
    TerminalTestCase::with_terminal_sized(80, 24)
        .enter_string("\u{1b}]10;漢;?\u{7}")
        .enter_string("\u{1b}]104;漢;1\u{7}")
        .enter_string("\u{1b}]4;1;漢;2;?\u{7}");
}

#[test]
fn many_large_images_stay_within_the_memory_budget() {
    let image = "\u{1b}]1337;File=inline=1;width=800px;height=4096px;preserveAspectRatio=0:iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAAC0lEQVR4nGNgAAIAAAUAAXpeqz8AAAAASUVORK5CYII=\u{7}\r\n";
    let mut terminal = TerminalTestCase::with_terminal_sized(80, 24);
    for _ in 0..40 {
        terminal.enter_string(image);
    }
}
