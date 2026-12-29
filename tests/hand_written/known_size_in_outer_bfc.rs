/// The floats and margins that reach out of a block with a known height count for the height of
/// the formatting context around it, when it is measured as well as when it is laid out
#[cfg(all(test, feature = "block_layout", feature = "float_layout", feature = "flexbox"))]
mod known_size_in_outer_bfc {
    use taffy::prelude::*;
    use taffy::style::Float;

    /// The height of `child` in a column flex container, which measures it, in a block
    fn heights(child: Style) -> (f32, f32) {
        let mut taffy: TaffyTree<()> = TaffyTree::new();
        let mut height = |display, flex_direction| {
            let inner = taffy.new_leaf(child.clone()).unwrap();
            let known = Style {
                display: Display::Block,
                size: Size { width: auto(), height: length(15.0) },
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
}
