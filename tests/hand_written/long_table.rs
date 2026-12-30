#[cfg(test)]
mod long_table {
    use taffy::prelude::*;
    use taffy::style::GridPlacement;
    use taffy::{GridTemplateAreas, TaffyTree};

    fn row_lines(start: usize, end: usize) -> Line<GridPlacement> {
        let line = |line: usize| GridPlacement::Line((line as i32).into());
        Line { start: line(start + 1), end: line(end + 1) }
    }

    /// A grid with `row_count` rows of 1px in its template and a child for each of the given ranges of rows
    fn layout(item_is_table: bool, row_count: usize, children: &[(usize, usize)]) -> (f32, Vec<(f32, f32)>) {
        let mut tree: TaffyTree<()> = TaffyTree::new();
        let children: Vec<NodeId> = children
            .iter()
            .map(|&(start, end)| {
                tree.new_leaf(Style { grid_row: row_lines(start, end), grid_column: line(1), ..Default::default() })
                    .unwrap()
            })
            .collect();
        let style = Style {
            display: Display::Grid,
            item_is_table,
            grid_template_rows: vec![length(1.0); row_count].into(),
            ..Default::default()
        };
        let root = tree.new_with_children(style, &children).unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        let extent = |child: &NodeId| {
            let layout = tree.layout(*child).unwrap();
            (layout.location.y, layout.location.y + layout.size.height)
        };
        (tree.layout(root).unwrap().size.height, children.iter().map(extent).collect())
    }

    #[test]
    fn a_table_has_all_of_its_rows() {
        for count in [10_000, 10_001, 32_767, 32_768, 65_535, 65_536, 100_000] {
            let (height, children) =
                layout(true, count, &[(0, 1), (count - 1, count), (count - 3, count), (9_999, count), (0, count)]);
            let end = count as f32;
            assert_eq!(height, end);
            assert_eq!(children, [(0.0, 1.0), (end - 1.0, end), (end - 3.0, end), (9_999.0, end), (0.0, end)]);
        }
    }

    /// <https://www.w3.org/TR/css-grid-1/#overlarge-grids>
    #[test]
    fn a_grid_and_the_implicit_rows_of_a_table_stay_limited() {
        let (height, children) = layout(false, 20_000, &[(0, 1), (15_000, 15_001), (1_000_000, 1_000_001)]);
        assert_eq!(height, 10_000.0);
        assert_eq!(children, [(0.0, 1.0), (9_999.0, 10_000.0), (9_999.0, 10_000.0)]);

        // A line past the last row of a table does not add rows to a long one
        let (height, children) = layout(true, 20_000, &[(1_000_000, 1_000_001), (19_998, 1_000_000)]);
        assert_eq!(height, 20_000.0);
        assert_eq!(children, [(19_999.0, 20_000.0), (19_998.0, 20_000.0)]);
    }

    /// The areas of a table do not add rows either
    #[test]
    fn the_rows_of_grid_areas_stay_limited() {
        for item_is_table in [false, true] {
            let mut tree: TaffyTree<()> = TaffyTree::new();
            let style = Style {
                display: Display::Grid,
                item_is_table,
                gap: length(1.0),
                grid_template_areas: Some(GridTemplateAreas { areas: vec![], row_count: 20_000, column_count: 1 }),
                ..Default::default()
            };
            let child = tree.new_leaf(Style::default()).unwrap();
            let root = tree.new_with_children(style, &[child]).unwrap();
            tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
            assert_eq!(tree.layout(root).unwrap().size.height, 9_999.0);
        }
    }

    /// Only the rows that are listed one by one are known to be there
    #[test]
    fn the_repeated_rows_of_a_table_stay_limited() {
        let mut tree: TaffyTree<()> = TaffyTree::new();
        let style = Style {
            display: Display::Grid,
            item_is_table: true,
            grid_template_rows: vec![repeat(20_000, vec![length(1.0)])].into(),
            ..Default::default()
        };
        let child = tree.new_leaf(Style::default()).unwrap();
        let root = tree.new_with_children(style, &[child]).unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        assert_eq!(tree.layout(root).unwrap().size.height, 10_000.0);
    }
}
