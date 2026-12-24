use super::*;

fn findings(source: &str) -> Vec<String> {
    let file = syn::parse_file(source).unwrap();
    let mut krate = Crate::default();
    let root = Pending {
        path: Vec::new(),
        file: "lib.rs".into(),
        dir: PathBuf::new(),
    };
    let mut unread = Vec::new();
    krate.collect(&root, &file.items, &[], &mut Vec::new(), &mut unread);
    assert!(unread.is_empty());
    report(&krate, "c")
        .iter()
        .map(|finding| finding.render(RULE.name))
        .collect()
}

const ADVICE: &str = "move what they share down into a module they can all import";

#[test]
fn siblings_that_import_each_other_are_a_cycle() {
    let source = "\
mod a {
    use super::b::B;
    pub struct A;
}
mod b {
    pub struct B;
    fn f() -> super::a::A { todo!() }
}
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:2: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
             (`super::b::B`, lib.rs:2), `b` → `a` (`super::a::A`, lib.rs:7); {ADVICE}"
        )]
    );
}

#[test]
fn a_longer_loop_is_one_finding() {
    let source = "\
mod a { use crate::b::B; pub struct A; }
mod b { use crate::d::D; pub struct B; }
mod d { use crate::a::A; pub struct D; }
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:1: module-cycles: `a`, `b`, `d` under `c` import each other: `a` → `b` \
             (`crate::b::B`, lib.rs:1), `b` → `d` (`crate::d::D`, lib.rs:2), `d` → `a` \
             (`crate::a::A`, lib.rs:3); {ADVICE}"
        )]
    );
}

#[test]
fn an_import_through_a_re_export_names_the_module_that_defines_it() {
    let source = "\
pub use b::B;
mod a { use crate::B; pub struct A; }
mod b { use super::a::A; pub struct B; }
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:2: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
             (`crate::B`, lib.rs:2), `b` → `a` (`super::a::A`, lib.rs:3); {ADVICE}"
        )]
    );
}

#[test]
fn a_cycle_is_reported_under_the_parent_the_siblings_share() {
    let source = "\
mod outer {
    mod a { use super::b::B; pub struct A; }
    mod b { use super::a::A; pub struct B; }
}
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:2: module-cycles: `a`, `b` under `c::outer` import each other: `a` → `b` \
             (`super::b::B`, lib.rs:2), `b` → `a` (`super::a::A`, lib.rs:3); {ADVICE}"
        )]
    );
}

#[test]
fn a_parent_and_its_child_may_import_each_other() {
    let source = "\
pub use a::A;
mod a { use super::B; pub struct A; }
pub struct B;
";
    assert_eq!(findings(source), Vec::<String>::new());
}

#[test]
fn one_way_imports_and_test_modules_are_not_cycles() {
    let source = "\
mod a {
    use super::b::B;
    pub struct A;
    #[cfg(test)]
    mod tests { use crate::d::D; }
}
mod b { pub struct B; }
mod d {
    use super::a::A;
    #[cfg(test)]
    use crate::b::B;
    pub struct D;
}
";
    assert_eq!(findings(source), Vec::<String>::new());
}

#[test]
fn a_path_inside_a_macro_call_is_an_import() {
    let source = "\
mod a {
    use super::b::B;
    pub struct A;
}
mod b {
    pub struct B;
    fn f() -> String { format!(\"{}\", std::any::type_name::<super::a::A>()) }
}
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:2: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
             (`super::b::B`, lib.rs:2), `b` → `a` (`super::a::A`, lib.rs:7); {ADVICE}"
        )]
    );
}

#[test]
fn a_macro_body_is_read_through_nested_macros_use_groups_and_globs() {
    let source = "\
mod a { use super::b::B; pub struct A; }
mod b {
    pub struct B;
    fn f() { assert!(matches!(super::a::A, _)); }
}
mod d { use super::e::E; pub struct D; }
mod e {
    pub struct E;
    m! { use super::{d::D}; }
}
mod g { use super::h::H; pub struct G; }
mod h {
    pub struct H;
    m!(use crate::g::*;);
}
";
    assert_eq!(
        findings(source),
        [
            format!(
                "lib.rs:1: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
                 (`super::b::B`, lib.rs:1), `b` → `a` (`super::a::A`, lib.rs:4); {ADVICE}"
            ),
            format!(
                "lib.rs:6: module-cycles: `d`, `e` under `c` import each other: `d` → `e` \
                 (`super::e::E`, lib.rs:6), `e` → `d` (`super::d::D`, lib.rs:9); {ADVICE}"
            ),
            format!(
                "lib.rs:11: module-cycles: `g`, `h` under `c` import each other: `g` → `h` \
                 (`super::h::H`, lib.rs:11), `h` → `g` (`crate::g`, lib.rs:14); {ADVICE}"
            ),
        ]
    );
}

#[test]
fn a_sibling_reached_through_a_glob_is_an_import() {
    let source = "\
mod a {
    use super::b::f;
    pub struct A;
}
mod b {
    use super::*;
    pub fn f() -> a::A { a::A }
}
mod d {
    use super::e::E;
    pub struct D;
}
mod e {
    use super::*;
    pub struct E;
    fn f() -> bool { matches!(d::D, d::D) }
}
";
    assert_eq!(
        findings(source),
        [
            format!(
                "lib.rs:2: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
                 (`super::b::f`, lib.rs:2), `b` → `a` (`a::A`, lib.rs:7); {ADVICE}"
            ),
            format!(
                "lib.rs:10: module-cycles: `d`, `e` under `c` import each other: `d` → `e` \
                 (`super::e::E`, lib.rs:10), `e` → `d` (`d::D`, lib.rs:16); {ADVICE}"
            ),
        ]
    );
}

#[test]
fn a_path_into_another_crate_is_not_a_sibling() {
    let source = "\
mod a {
    use super::b::B;
    pub struct A;
}
mod b {
    use super::*;
    use log::log;
    pub struct B;
    fn f() -> ::a::A { log::x(); m!(::a::A, <T>::a::A) }
}
";
    assert_eq!(findings(source), Vec::<String>::new());
    assert_eq!(
        findings_in_b("use super::*;\nuse std::fmt as a;\nfn f() { a::A }"),
        Vec::<String>::new()
    );
}

#[test]
fn globs_that_lead_back_to_each_other_do_not_hide_a_later_one() {
    let source = "\
pub use a::*;
pub use b::*;
pub use d::*;
mod a { use super::*; pub struct A; }
mod b { use super::*; use other::*; pub struct B; fn f() { D::new(); std::process::exit(0) } }
mod d { use super::b::B; pub struct D; }
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:5: module-cycles: `b`, `d` under `c` import each other: `b` → `d` \
             (`D::new`, lib.rs:5), `d` → `b` (`super::b::B`, lib.rs:6); {ADVICE}"
        )]
    );
}

/// The findings when `b`, which `a` imports, holds `body`, one item or `use` a line.
fn findings_in_b(body: &str) -> Vec<String> {
    findings(&format!(
        "mod a {{ use super::b::B; pub struct A; }}\nmod b {{\npub struct B;\n{body}\n}}\n"
    ))
}

fn b_imports_a(path: &str, line: usize) -> [String; 1] {
    [format!(
        "lib.rs:1: module-cycles: `a`, `b` under `c` import each other: `a` → `b` \
         (`super::b::B`, lib.rs:1), `b` → `a` (`{path}`, lib.rs:{line}); {ADVICE}"
    )]
}

#[test]
fn a_glob_that_brings_in_no_module_does_not_hide_a_later_one() {
    for uses in [
        "pub enum K { X } use K::*;",
        "pub enum K { X } use super::b::K::*;",
        "use other::*;",
        "use log::log; use log::*;",
        "mod x { use std::fmt as a; } use x::*;",
    ] {
        assert_eq!(
            findings_in_b(&format!("{uses}\nuse super::*;\nfn f() -> a::A {{ a::A }}")),
            b_imports_a("a::A", 6),
            "{uses}"
        );
    }
}

#[test]
fn a_glob_may_open_with_a_name_another_glob_brings_in() {
    let source = "\
pub use p::d::*;
mod p {
    use crate as root;
    mod b { use super::*; use root::*; pub struct B; fn f() { D::new(); } }
    mod d { use super::b::B; pub struct D; }
}
";
    assert_eq!(
        findings(source),
        [format!(
            "lib.rs:4: module-cycles: `b`, `d` under `c::p` import each other: `b` → `d` \
             (`D::new`, lib.rs:4), `d` → `b` (`super::b::B`, lib.rs:5); {ADVICE}"
        )]
    );
}

#[test]
fn a_re_export_is_followed_however_long_its_chain() {
    let aliases: Vec<String> = (0..300)
        .map(|n| format!("pub use A{n} as A{};", n + 1))
        .collect();
    let source = format!(
        "mod a {{ use super::b::B; pub struct A; }}\n\
         mod b {{ use crate::A300; pub struct B; }}\n\
         pub use a::A as A0;\n{}",
        aliases.join("\n")
    );
    assert_eq!(findings(&source), b_imports_a("crate::A300", 2));
}

#[test]
fn a_name_a_macro_fills_in_is_not_a_sibling() {
    for (item, path) in [
        ("macro_rules! m { ($a:ident) => { $a::A }; }", None),
        ("fn f() { quote!(#a::A) }", None),
        (
            "macro_rules! m { () => { $crate::a::A }; }",
            Some("crate::a::A"),
        ),
        (
            "macro_rules! m { ($x:ident) => { $x::g(a::A) }; }",
            Some("a::A"),
        ),
    ] {
        let expected = path.map_or_else(Vec::new, |path| b_imports_a(path, 5).to_vec());
        assert_eq!(
            findings_in_b(&format!("use super::*;\n{item}")),
            expected,
            "{item}"
        );
    }
}

#[test]
fn a_name_local_to_an_item_is_not_a_sibling() {
    for item in [
        "fn f<a: Default>() -> a { m!(a::A); a::A }",
        "impl<a: Default> B { fn f() -> a { a::A } }",
        "impl B { fn f<a: Default>() -> a { a::A } }",
        "trait T { fn f<a: Default>() -> a { a::A } }",
        "fn f() { a::A; struct a; }",
        "fn f() { use std::fmt as a; a::A; }",
    ] {
        assert_eq!(
            findings_in_b(&format!("use super::*;\n{item}")),
            Vec::<String>::new(),
            "{item}"
        );
    }
}

#[test]
fn a_local_name_ends_with_its_scope() {
    for item in [
        "impl B { fn f<a>() {} fn g() { a::A } }",
        "trait T { fn f<a>() {} fn g() { a::A } }",
        "fn f() { { struct a; } a::A }",
        "fn f() { fn g<a>() {} a::A }",
    ] {
        assert_eq!(
            findings_in_b(&format!("use super::*;\n{item}")),
            b_imports_a("a::A", 5),
            "{item}"
        );
    }
}

#[test]
fn a_use_inside_a_function_is_an_import() {
    assert_eq!(
        findings_in_b("fn f() { use super::a; a::A }"),
        b_imports_a("super::a", 4)
    );
}
