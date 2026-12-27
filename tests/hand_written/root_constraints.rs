#[cfg(test)]
mod root_constraints {
    use taffy::prelude::{FromLength, FromPercent};
    use taffy::style_helpers::{TaffyMaxContent, auto, length};
    use taffy::{AvailableSpace, BoxSizing, Direction, Display, LengthPercentageAuto, Rect, Size, Style, TaffyTree};
    use taffy_test_helpers::new_test_tree;

    #[test]
    fn root_with_percentage_size() {
        let mut taffy = new_test_tree();
        let node = taffy
            .new_leaf(taffy::style::Style {
                size: taffy::geometry::Size {
                    width: taffy::style::Dimension::from_percent(1.0),
                    height: taffy::style::Dimension::from_percent(1.0),
                },
                ..Default::default()
            })
            .unwrap();

        taffy
            .compute_layout(
                node,
                taffy::geometry::Size {
                    width: AvailableSpace::Definite(100.0),
                    height: AvailableSpace::Definite(200.0),
                },
            )
            .unwrap();
        let layout = taffy.layout(node).unwrap();

        assert_eq!(layout.size.width, 100.0);
        assert_eq!(layout.size.height, 200.0);
    }

    #[test]
    fn root_with_no_size() {
        let mut taffy = new_test_tree();
        let node = taffy.new_leaf(taffy::style::Style::default()).unwrap();

        taffy
            .compute_layout(
                node,
                taffy::geometry::Size {
                    width: AvailableSpace::Definite(100.0),
                    height: AvailableSpace::Definite(100.0),
                },
            )
            .unwrap();
        let layout = taffy.layout(node).unwrap();

        assert_eq!(layout.size.width, 0.0);
        assert_eq!(layout.size.height, 0.0);
    }

    #[test]
    fn root_with_larger_size() {
        let mut taffy = new_test_tree();
        let node = taffy
            .new_leaf(taffy::style::Style {
                size: taffy::geometry::Size {
                    width: taffy::style::Dimension::from_length(200.0),
                    height: taffy::style::Dimension::from_length(200.0),
                },
                ..Default::default()
            })
            .unwrap();

        taffy
            .compute_layout(
                node,
                taffy::geometry::Size {
                    width: AvailableSpace::Definite(100.0),
                    height: AvailableSpace::Definite(100.0),
                },
            )
            .unwrap();
        let layout = taffy.layout(node).unwrap();

        assert_eq!(layout.size.width, 200.0);
        assert_eq!(layout.size.height, 200.0);
    }

    #[test]
    fn root_padding_and_border_larger_than_definite_size() {
        let mut tree: TaffyTree<()> = TaffyTree::with_capacity(16);

        let child = tree.new_leaf(Style::default()).unwrap();

        let root = tree
            .new_with_children(
                Style {
                    size: Size { width: length(10.0), height: length(10.0) },
                    padding: Rect { left: length(10.0), right: length(10.0), top: length(10.0), bottom: length(10.0) },

                    border: Rect { left: length(10.0), right: length(10.0), top: length(10.0), bottom: length(10.0) },
                    ..Default::default()
                },
                &[child],
            )
            .unwrap();

        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();

        let layout = tree.layout(root).unwrap();

        assert_eq!(layout.size.width, 40.0);
        assert_eq!(layout.size.height, 40.0);
    }

    /// The x position and width of a block root 1000px of space is available to, and the width of its child.
    fn root_in_1000px(style: Style) -> (f32, f32, f32) {
        let mut tree = new_test_tree();
        let child = tree.new_leaf(Style { display: Display::Block, ..Default::default() }).unwrap();
        let root = tree.new_with_children(Style { display: Display::Block, ..style }, &[child]).unwrap();
        let space = Size { width: AvailableSpace::Definite(1000.0), height: AvailableSpace::Definite(500.0) };
        tree.compute_layout(root, space).unwrap();
        // The second layout is served from the cache.
        tree.compute_layout(root, space).unwrap();
        let layout = tree.layout(root).unwrap();
        (layout.location.x, layout.size.width, tree.layout(child).unwrap().size.width)
    }

    fn horizontal(left: LengthPercentageAuto, right: LengthPercentageAuto) -> Rect<LengthPercentageAuto> {
        Rect { left, right, top: length(0.0), bottom: length(0.0) }
    }

    #[test]
    fn auto_width_root_obeys_min_and_max_width() {
        let max = |width| Style { max_size: Size { width, height: auto() }, ..Default::default() };
        assert_eq!(root_in_1000px(max(length(600.0))), (0.0, 600.0, 600.0));
        assert_eq!(root_in_1000px(max(LengthPercentageAuto::from_percent(0.5))), (0.0, 500.0, 500.0));
        assert_eq!(root_in_1000px(max(length(1200.0))), (0.0, 1000.0, 1000.0));
        let min = Style { min_size: Size { width: length(1200.0), height: auto() }, ..Default::default() };
        assert_eq!(root_in_1000px(min), (0.0, 1200.0, 1200.0));
        // The maximum applies to the content box here.
        let padded = Style {
            box_sizing: BoxSizing::ContentBox,
            padding: Rect { left: length(10.0), right: length(10.0), top: length(0.0), bottom: length(0.0) },
            ..max(length(600.0))
        };
        assert_eq!(root_in_1000px(padded), (0.0, 620.0, 600.0));
    }

    #[test]
    fn auto_margins_of_the_root_share_the_free_space() {
        let style = |left, right| Style {
            max_size: Size { width: length(600.0), height: auto() },
            margin: horizontal(left, right),
            ..Default::default()
        };
        assert_eq!(root_in_1000px(style(auto(), auto())), (200.0, 600.0, 600.0));
        assert_eq!(root_in_1000px(style(auto(), length(50.0))), (350.0, 600.0, 600.0));
        assert_eq!(root_in_1000px(style(length(50.0), auto())), (50.0, 600.0, 600.0));
        // Without free space an auto margin is zero.
        let wide = Style { size: Size { width: length(1200.0), height: auto() }, ..style(auto(), auto()) };
        let wide = Style { max_size: Size::auto(), ..wide };
        assert_eq!(root_in_1000px(wide), (0.0, 1200.0, 1200.0));
        let rtl = |left, right| Style { direction: Direction::Rtl, ..style(left, right) };
        assert_eq!(root_in_1000px(rtl(auto(), auto())), (200.0, 600.0, 600.0));
        assert_eq!(root_in_1000px(rtl(length(50.0), auto())), (50.0, 600.0, 600.0));
        assert_eq!(root_in_1000px(rtl(length(50.0), length(50.0))), (350.0, 600.0, 600.0));
    }
}
