use super::*;

fn version_of(raw: &str) -> Option<&str> {
    parse_min_version(raw).map(|r| r.version)
}

#[test]
fn parse_min_version_strips_prefix() {
    assert_eq!(version_of("version>=1.20"), Some("1.20"));
}

#[test]
fn parse_min_version_tolerates_whitespace() {
    assert_eq!(version_of("  version>= 1.20.4 "), Some("1.20.4"));
}

#[test]
fn parse_min_version_returns_none_for_other_shapes() {
    assert_eq!(version_of("version<=1.21"), None);
    assert_eq!(version_of("1.20"), None);
}

#[test]
fn parse_min_version_accepts_whitespace_before_the_operator() {
    for raw in [
        "version >= 1.20.4",
        "version >=1.20.4",
        "version>= 1.20.4",
        "  version  >=  1.20.4  ",
    ] {
        assert_eq!(version_of(raw), Some("1.20.4"), "{raw:?}");
    }
}

#[test]
fn a_floor_may_name_the_edition_it_is_written_in() {
    for (raw, edition) in [
        ("java version>=1.21.4", Edition::Java),
        ("bedrock version>=1.21.40", Edition::Bedrock),
        ("  java   version >= 1.21.4  ", Edition::Java),
    ] {
        let parsed = parse_requirement(raw).unwrap_or_else(|e| panic!("{raw:?}: {e}"));
        assert_eq!(parsed.edition, Some(edition), "{raw:?}");
    }
    assert_eq!(
        parse_requirement("version>=1.21.4")
            .expect("unscoped")
            .edition,
        None,
    );
}

#[test]
fn a_scope_that_is_not_an_edition_is_named_as_a_scope() {
    assert_eq!(
        parse_requirement("jaba version>=1.21"),
        Err(RequirementError::UnknownEditionScope("jaba".to_owned())),
    );
    // No subject after it, so no floor to scope.
    assert_eq!(
        parse_requirement("jaba"),
        Err(RequirementError::NotAVersionRequirement),
    );
    // A word abutting the subject is one word, not a scope.
    assert_eq!(
        parse_requirement("javaversion>=1.21"),
        Err(RequirementError::NotAVersionRequirement),
    );
}

#[test]
fn parse_requirement_names_the_part_that_is_wrong() {
    assert_eq!(
        parse_requirement("version<1.20"),
        Err(RequirementError::UnsupportedOperator("<".to_owned())),
    );
    assert_eq!(
        parse_requirement("version>="),
        Err(RequirementError::EmptyVersion),
    );
    assert_eq!(
        parse_requirement("nonsense"),
        Err(RequirementError::NotAVersionRequirement),
    );
    assert_eq!(
        parse_requirement("version>=1.21 extra"),
        Err(RequirementError::TrailingTokens("extra".to_owned())),
    );
    assert_eq!(
        parse_requirement("version>=1.a"),
        Err(RequirementError::Component {
            version: "1.a".to_owned(),
            component: "a".to_owned(),
        }),
    );
    assert_eq!(
        parse_requirement("version>=1..2"),
        Err(RequirementError::Component {
            version: "1..2".to_owned(),
            component: String::new(),
        }),
    );
}

#[test]
fn a_refused_component_is_told_which_rule_it_breaks() {
    for (component, rule) in [
        ("4+b1", "holds `+`, not an ASCII letter or digit"),
        ("4_1", "holds `_`, not an ASCII letter or digit"),
        ("4\u{e9}", "holds `\u{e9}`, not an ASCII letter or digit"),
        ("x", "does not begin with a digit"),
        ("+4", "does not begin with a digit"),
    ] {
        let version = format!("1.21.{component}");
        let floor = format!("version>={version}");
        assert_eq!(
            parse_requirement(&floor).map_err(|e| e.to_string()),
            Err(format!(
                "version `{version}` has the component `{component}`, which {rule}. A version is \
                 dot-separated components of letters and digits, each beginning with a digit, as in \
                 `1.21.4`, `1.21.4-rc1`, or `24w14a`"
            )),
        );
    }
}

#[test]
fn the_label_shapes_the_spec_names_are_accepted() {
    for raw in [
        "version>=1.21.4-rc1",
        "version>=1.21.4-pre.2",
        "version>=26.3-rc-1",
        "version>=26.3-pre-1",
        "version>=26.3-snapshot-10",
        "version>=24w14a",
        "version>=2026.1",
        "version>=1.21.4",
    ] {
        assert!(parse_min_version(raw).is_some(), "{raw:?}");
    }
}

#[test]
fn a_component_that_does_not_open_with_a_digit_is_refused() {
    for raw in ["version>=1.a", "version>=x", "version>=1.2.beta"] {
        assert!(
            matches!(
                parse_requirement(raw),
                Err(RequirementError::Component { .. }),
            ),
            "{raw:?} -> {:?}",
            parse_requirement(raw),
        );
    }
}

#[test]
fn a_pre_release_tag_that_is_not_one_is_refused() {
    for raw in [
        "version>=1.21.4-",
        "version>=1.21.4-rc/1",
        "version>=1.21.4-.",
        "version>=26.3-rc-",
        "version>=26.3-rc--1",
        "version>=26.3-rc.-1",
    ] {
        assert!(
            matches!(
                parse_requirement(raw),
                Err(RequirementError::PreRelease { .. }),
            ),
            "{raw:?} -> {:?}",
            parse_requirement(raw),
        );
    }
}

#[test]
fn a_malformed_pre_release_tag_is_named_whole_in_the_refusal() {
    let refusal = parse_requirement("version>=26.3-rc--1");
    assert_eq!(
        refusal,
        Err(RequirementError::PreRelease {
            version: "26.3-rc--1".to_owned(),
            tag: "rc--1".to_owned(),
        }),
    );
    assert_eq!(
        refusal.expect_err("refused").to_string(),
        "version `26.3-rc--1` has the pre-release tag `rc--1`, which is not letters and digits \
         separated by `.` or `-`, as in `1.21.4-rc1` or `26.3-rc-1`",
    );
}

#[test]
fn the_two_component_failures_read_differently() {
    let letters = parse_requirement("version>=1.beta").expect_err("not a component");
    let overflow = parse_requirement("version>=4294967296").expect_err("too large");
    assert_eq!(letters.kind(), "component_not_a_number");
    assert_eq!(overflow.kind(), "component_too_large");
    assert!(letters.to_string().contains("beta"), "{letters}");
    assert!(
        !letters.to_string().contains("4294967295"),
        "a component of letters is not a number out of range: {letters}",
    );
    assert!(overflow.to_string().contains("4294967295"), "{overflow}");
}

#[test]
fn an_empty_component_says_so() {
    let text = parse_requirement("version>=1..2")
        .expect_err("empty component")
        .to_string();
    assert!(
        text.contains("empty component"),
        "the message should name the shape of the mistake: {text}",
    );
}

#[test]
fn parse_requirement_names_an_operator_it_does_not_know() {
    for operator in ["<", "<=", ">", "==", "=", "=>", "=<", "!=", "~>", "^"] {
        assert!(
            matches!(
                parse_requirement(&format!("version{operator}1.20")),
                Err(RequirementError::UnsupportedOperator(ref found)) if found == operator,
            ),
            "{operator}",
        );
    }
}

#[test]
fn parse_requirement_refuses_a_component_too_large_to_be_a_version() {
    assert_eq!(
        parse_requirement("version>=4294967296"),
        Err(RequirementError::ComponentTooLarge {
            version: "4294967296".to_owned(),
            component: "4294967296".to_owned(),
        }),
    );
    assert_eq!(version_of("version>=4294967295"), Some("4294967295"));
}

#[test]
fn parse_requirement_refuses_a_signed_component() {
    for raw in ["version>=+1", "version>=1.+0", "version>=+1.+20"] {
        assert!(
            matches!(
                parse_requirement(raw),
                Err(RequirementError::Component { .. }),
            ),
            "{raw:?} -> {:?}",
            parse_requirement(raw),
        );
    }
    // `-1` is an empty core with a pre-release tag.
    assert!(
        matches!(
            parse_requirement("version>=-1"),
            Err(RequirementError::Component { .. }),
        ),
        "{:?}",
        parse_requirement("version>=-1"),
    );
}

#[test]
fn parse_min_version_rejects_empty_payload() {
    assert_eq!(version_of("version>="), None);
    assert_eq!(version_of("version>=  "), None);
}

#[test]
fn parse_min_version_rejects_non_numeric_segments() {
    assert_eq!(version_of("version>=1.a"), None);
    assert_eq!(version_of("version>=1..2"), None);
}

#[test]
fn compare_versions_is_numeric_per_component() {
    assert_eq!(compare_versions("1.20", "1.20"), Ordering::Equal);
    assert_eq!(compare_versions("1.20", "1.20.4"), Ordering::Less);
    assert_eq!(compare_versions("1.20.4", "1.20"), Ordering::Greater);
    assert_eq!(compare_versions("1.21", "1.20.4"), Ordering::Greater);
    assert_eq!(compare_versions("1.2", "1.10"), Ordering::Less);
}

#[test]
fn a_pre_release_sorts_below_its_release() {
    assert_eq!(compare_versions("1.21.4-rc1", "1.21.4"), Ordering::Less);
    assert_eq!(compare_versions("1.21.4", "1.21.4-rc1"), Ordering::Greater);
    assert_eq!(compare_versions("1.21.4-rc1", "1.21.4-rc2"), Ordering::Less);
    assert_eq!(
        compare_versions("1.21.4-rc1", "1.21.4-rc1"),
        Ordering::Equal,
    );
    assert_eq!(compare_versions("1.21.4-rc1", "1.21"), Ordering::Greater);
    assert_eq!(compare_versions("26.3-rc-1", "26.3"), Ordering::Less);
}

#[test]
fn a_pre_release_tag_orders_its_numeric_runs_as_numbers() {
    assert_eq!(compare_versions("26.3-rc-2", "26.3-rc-10"), Ordering::Less);
    assert_eq!(compare_versions("26.3-rc", "26.3-rc-1"), Ordering::Less);
    assert_eq!(compare_versions("1.13-pre2", "1.13-pre10"), Ordering::Less);
}

#[test]
fn a_pre_release_tag_s_separators_and_letter_digit_boundaries_carry_no_information() {
    for (left, right) in [
        ("1.21.4-rc1", "1.21.4-rc-1"),
        ("1.21.4-rc1", "1.21.4-rc.1"),
        ("26.3-rc-1", "26.3-rc.1"),
        ("26.3-rc-1", "26.3-rc1"),
        ("26.3-snapshot-1", "26.3-snapshot1"),
    ] {
        assert_eq!(
            compare_versions(left, right),
            Ordering::Equal,
            "{left} {right}"
        );
    }
    assert_eq!(
        compare_versions("1.21.4-rc1", "1.21.4-rc-2"),
        Ordering::Less
    );
}

#[test]
fn compare_versions_treats_trailing_zero_as_equal() {
    assert_eq!(compare_versions("1.20", "1.20.0"), Ordering::Equal);
    assert_eq!(compare_versions("1.20.0.0", "1.20"), Ordering::Equal);
    assert_eq!(compare_versions("1.20", "1.020"), Ordering::Equal);
    assert_eq!(compare_versions("1.0007", "1.7"), Ordering::Equal);
}

#[test]
fn compare_versions_orders_digits_past_u32_by_value() {
    assert_eq!(compare_versions("4294967296", "999"), Ordering::Greater);
    assert_eq!(compare_versions("999", "4294967296"), Ordering::Less);
    assert_eq!(
        compare_versions("99999999999", "100000000000"),
        Ordering::Less,
    );
    assert_eq!(compare_versions("4294967296", "4294967297"), Ordering::Less,);
    assert_eq!(
        compare_versions("4294967296", "4294967296"),
        Ordering::Equal,
    );
    assert_eq!(
        compare_versions("04294967296", "4294967296"),
        Ordering::Equal,
    );
    assert_eq!(
        compare_versions("04294967296", "4294967297"),
        Ordering::Less,
    );
    assert_eq!(compare_versions("1.20", "1.20.000"), Ordering::Equal);
    assert_eq!(compare_versions("1.4294967296", "1.999"), Ordering::Greater);
}

#[test]
fn compare_versions_is_a_total_order_on_input_the_grammar_refuses() {
    const ALPHABET: &[&str] = &[
        "",
        "0",
        "00",
        "1",
        "1.",
        ".1",
        "1.0",
        "1.00",
        "1.20",
        "1.21",
        "1.21.0",
        "999",
        "5abc",
        "a",
        "x",
        "24w14a",
        "4294967296",
        "04294967296",
        "4294967297",
        "1.4294967296",
        "1.+0",
        "-",
        "1.21-",
        "1.21-rc1",
        "1.21-rc10",
        "1.21-rc-1",
        "1.21-rc.1",
        "1.21-rc-01",
        "1.21-rc-10",
        "1.21-rc",
        "1.21-rc-a",
        "1.21-1",
        "1.21-rc-",
        "1.21--",
    ];

    for &a in ALPHABET {
        assert_eq!(compare_versions(a, a), Ordering::Equal, "{a:?}");
        for &b in ALPHABET {
            assert_eq!(
                compare_versions(a, b).reverse(),
                compare_versions(b, a),
                "not antisymmetric: {a:?} vs {b:?}",
            );
            assert_eq!(
                normalized_label(a) == normalized_label(b),
                compare_versions(a, b).is_eq(),
                "normalized apart from the order: {a:?} vs {b:?}",
            );
            for &c in ALPHABET {
                if compare_versions(a, b).is_le() && compare_versions(b, c).is_le() {
                    assert!(
                        compare_versions(a, c).is_le(),
                        "not transitive: {a:?} <= {b:?} <= {c:?} but {a:?} > {c:?}",
                    );
                }
            }
        }
    }
}

#[test]
fn a_component_that_is_not_a_number_sorts_above_every_number() {
    assert_eq!(compare_versions("5abc", "999"), Ordering::Greater);
    assert_eq!(compare_versions("5abc", "4294967296"), Ordering::Greater);
    assert_eq!(compare_versions("a", "99999999999"), Ordering::Greater);
    // An empty component is not a number either.
    assert_eq!(compare_versions("1.", "1.0"), Ordering::Greater);
    assert_eq!(compare_versions("1.0", "1."), Ordering::Less);
}

#[test]
fn dotted_decimal_is_what_it_says() {
    for yes in ["1", "1.20", "1.21.4", "0.0", "4294967296"] {
        assert!(is_dotted_decimal(yes), "{yes:?}");
    }
    for no in ["1.21.4-rc1", "24w14a", "1.a", "1.", "", "1..2"] {
        assert!(!is_dotted_decimal(no), "{no:?}");
    }
}
