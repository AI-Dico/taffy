/// The floats and margins that reach out of a block with a known height count for the height of
/// the formatting context around it, when it is measured as well as when it is laid out
#[cfg(all(test, feature = "block_layout", feature = "float_layout", feature = "flexbox"))]
mod known_size_in_outer_bfc {
    use taffy::prelude::*;
    use taffy::style::Float;

    /// The height of `child` in a column flex container, which measures it, in a block
    fn heights(child: Style) -> (f32, f32) {
        limited_heights(child, auto(), 15.0)
    }

    /// Like `heights`, for a parent with this minimum and preferred height
    fn limited_heights(child: Style, min_height: Dimension, known_height: f32) -> (f32, f32) {
        let mut taffy: TaffyTree<()> = TaffyTree::new();
        let mut height = |display, flex_direction| {
            let inner = taffy.new_leaf(child.clone()).unwrap();
            let known = Style {
                display: Display::Block,
                size: Size { width: auto(), height: length(known_height) },
                min_size: Size { width: auto(), height: min_height },
                ..Default::default()
            };
            let known = taffy.new_with_children(known, &[inner]).unwrap();
            let item =
                taffy.new_with_children(Style { display: Display::Block, ..Default::default() }, &[known]).unwrap();
            // The item is a formatting context, as in a flex container
            let item_box = Style { display: Display::FlowRoot, ..Default::default() };
            let item = taffy.new_with_children(item_box, &[item]).unwrap();
            let style = Style {
                display,
                flex_direction,
                size: Size { width: length(100.0), height: auto() },
                ..Default::default()
            };
            let root = taffy.new_with_children(style, &[item]).unwrap();
            taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
            taffy.layout(root).unwrap().size.height
        };
        (height(Display::Flex, FlexDirection::Column), height(Display::Block, FlexDirection::Row))
    }

    #[test]
    fn float_taller_than_the_block() {
        let size = Size { width: length(10.0), height: length(45.0) };
        let float = Style { display: Display::Block, float: Float::Left, size, ..Default::default() };
        assert_eq!(heights(float), (45.0, 45.0));
    }

    #[test]
    fn negative_margin_through_the_top_edge() {
        let mut child = Style { display: Display::Block, ..Default::default() };
        child.margin.top = length(-8.0);
        assert_eq!(heights(child), (7.0, 7.0));
    }

    #[test]
    fn floats_and_margins_out_of_a_block_as_high_as_its_content() {
        let size = Size { width: length(10.0), height: length(45.0) };
        let float = Style { display: Display::Block, float: Float::Left, size, ..Default::default() };
        assert_eq!(limited_heights(float, Dimension::min_content(), 15.0), (45.0, 45.0));

        let mut empty = Style { display: Display::Block, ..Default::default() };
        empty.margin.bottom = length(8.0);
        assert_eq!(limited_heights(empty, Dimension::min_content(), 0.0), (8.0, 8.0));

        let size = Size { width: length(10.0), height: length(45.0) };
        let mut high = Style { display: Display::Block, size, ..Default::default() };
        high.margin.top = length(-8.0);
        high.margin.bottom = length(3.0);
        assert_eq!(limited_heights(high, Dimension::max_content(), 15.0), (37.0, 37.0));
    }
}
