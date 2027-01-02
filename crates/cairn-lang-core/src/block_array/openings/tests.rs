use super::*;

#[test]
fn from_ident_parses_four_cardinals() {
    assert_eq!(WallSide::from_ident("front"), Some(WallSide::Front));
    assert_eq!(WallSide::from_ident("back"), Some(WallSide::Back));
    assert_eq!(WallSide::from_ident("left"), Some(WallSide::Left));
    assert_eq!(WallSide::from_ident("right"), Some(WallSide::Right));
    assert_eq!(WallSide::from_ident("up"), None);
}
