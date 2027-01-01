//! The glyphs `cairn lower`'s ASCII view draws each palette entry with, at each width.

use super::ascii_glyphs;

#[test]
fn an_air_only_palette_draws_air_as_one_dot() {
    assert_eq!(ascii_glyphs(1), ["."]);
}

#[test]
fn each_of_the_first_92_entries_past_air_takes_one_character_of_the_alphabet_in_order() {
    assert_eq!(
        ascii_glyphs(93).concat(),
        ".#abcdefghijklmnopqrstuvwxyz0123456789\
         ABCDEFGHIJKLMNOPQRSTUVWXYZ!\"$%&'()*+,-/:;<=>@[\\]^_`{|}~",
    );
}

#[test]
fn a_palette_past_the_alphabet_draws_every_entry_with_two_characters() {
    let glyphs = ascii_glyphs(94);
    assert_eq!(
        (&*glyphs[0], &*glyphs[1], &*glyphs[92], &*glyphs[93]),
        ("..", "##", "#~", "a#"),
    );
    let glyphs = ascii_glyphs(8465);
    assert_eq!((&*glyphs[0], &*glyphs[8464]), ("..", "~~"));
}

#[test]
fn a_palette_past_two_characters_draws_every_entry_with_three() {
    let glyphs = ascii_glyphs(8466);
    assert_eq!(
        (&*glyphs[0], &*glyphs[1], &*glyphs[8465]),
        ("...", "###", "a##"),
    );
}
