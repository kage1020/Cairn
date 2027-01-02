use super::*;

/// A footprint nine columns wide and seven deep, its low corner at `(1, 2)`.
const PLOT: Plot = Plot {
    low: (1, 2),
    w: 9,
    h: 7,
};

#[test]
fn each_wall_runs_from_its_left_end_as_seen_from_outside() {
    let ends = [
        (WallSide::Front, 9, (1, 8), (9, 8)),
        (WallSide::Back, 9, (9, 2), (1, 2)),
        (WallSide::Left, 7, (1, 2), (1, 8)),
        (WallSide::Right, 7, (9, 8), (9, 2)),
    ];
    for (side, length, first, last) in ends {
        assert_eq!(PLOT.wall_length(side), length, "{side:?}");
        assert_eq!(PLOT.wall_column(side, 0), Some(first), "{side:?}");
        assert_eq!(PLOT.wall_column(side, length - 1), Some(last), "{side:?}");
        assert_eq!(PLOT.wall_column(side, length), None, "{side:?}");
    }
}

#[test]
fn a_plot_holds_its_own_columns_and_no_other() {
    let held: Vec<(u32, u32)> = (0..12)
        .flat_map(|z| (0..12).map(move |x| (x, z)))
        .filter(|&column| PLOT.holds(column, 0))
        .collect();
    assert_eq!(held, PLOT.columns().collect::<Vec<_>>());
    assert_eq!((held.first(), held.last()), (Some(&(1, 2)), Some(&(9, 8))));
}

#[test]
fn an_edge_column_is_one_an_inset_leaves_out() {
    for column in PLOT.columns() {
        assert_eq!(PLOT.on_edge(column), !PLOT.holds(column, 1), "{column:?}");
    }
    assert!(!PLOT.on_edge((0, 2)));
    assert_eq!(
        PLOT.columns()
            .filter(|&column| PLOT.holds(column, 1))
            .count(),
        7 * 5,
    );
}
