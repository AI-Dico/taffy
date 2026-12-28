//! Sizing of tables (`item_is_table: true`) in block containers.
//!
//! A table is never narrower than its content, whatever its `width` and `max-width`
//! (<https://www.w3.org/TR/css-tables-3/#computing-the-table-width>), so only the table itself can
//! tell how wide it is.
#[cfg(all(test, feature = "block_layout"))]
mod block_table {
    use taffy::prelude::*;
    use taffy::{
        Layout, LayoutBlockContainer, LayoutInput, LayoutOutput, LayoutPartialTree, RequestedAxis, RunMode,
        TraversePartialTree, compute_block_layout,
    };

    const CONTAINER: NodeId = NodeId::new(0);
    const ITEM: NodeId = NodeId::new(1);

    /// A block with a single item whose content is 60px wide
    struct Tree {
        container_style: Style,
        item_style: Style,
    }

    impl TraversePartialTree for Tree {
        type ChildIter<'a> = std::option::IntoIter<NodeId>;

        fn child_ids(&self, node: NodeId) -> Self::ChildIter<'_> {
            (node == CONTAINER).then_some(ITEM).into_iter()
        }

        fn child_count(&self, node: NodeId) -> usize {
            self.child_ids(node).len()
        }

        fn get_child_id(&self, node: NodeId, index: usize) -> NodeId {
            self.child_ids(node).nth(index).unwrap()
        }
    }

    impl LayoutPartialTree for Tree {
        type CoreContainerStyle<'a> = &'a Style;
        type CustomIdent = String;

        fn get_core_container_style(&self, node: NodeId) -> Self::CoreContainerStyle<'_> {
            if node == CONTAINER { &self.container_style } else { &self.item_style }
        }

        fn set_unrounded_layout(&mut self, _: NodeId, _: &Layout) {}

        fn compute_child_layout(&mut self, _: NodeId, inputs: LayoutInput) -> LayoutOutput {
            LayoutOutput::from_outer_size(inputs.known_dimensions.unwrap_or(Size { width: 60.0, height: 10.0 }))
        }
    }

    impl LayoutBlockContainer for Tree {
        type BlockContainerStyle<'a> = &'a Style;
        type BlockItemStyle<'a> = &'a Style;

        fn get_block_container_style(&self, node: NodeId) -> Self::BlockContainerStyle<'_> {
            self.get_core_container_style(node)
        }

        fn get_block_child_style(&self, node: NodeId) -> Self::BlockItemStyle<'_> {
            self.get_core_container_style(node)
        }
    }

    /// The width of a shrink-to-fit block around `item_style`
    fn container_width(item_style: Style) -> f32 {
        let container_style = Style { display: Display::Block, ..Default::default() };
        let mut tree = Tree { container_style, item_style };
        let inputs =
            LayoutInput { run_mode: RunMode::ComputeSize, axis: RequestedAxis::Horizontal, ..LayoutInput::HIDDEN };
        compute_block_layout(&mut tree, CONTAINER, inputs, None).size.width
    }

    #[test]
    fn container_makes_room_for_a_table_wider_than_its_width() {
        let style = Style {
            display: Display::Block,
            size: Size { width: length(30.0), height: auto() },
            margin: Rect { left: length(5.0), right: length(5.0), ..Rect::zero() },
            ..Default::default()
        };
        assert_eq!(container_width(style.clone()), 40.0);
        assert_eq!(container_width(Style { item_is_table: true, ..style }), 70.0);
    }
}
