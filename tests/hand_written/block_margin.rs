#![cfg(feature = "block_layout")]
use taffy::prelude::*;
use taffy_test_helpers::new_test_tree;

fn block(margin_top: f32, margin_bottom: f32, height: Dimension) -> Style {
    Style {
        display: Display::Block,
        size: Size { width: auto(), height },
        margin: Rect { left: zero(), right: zero(), top: length(margin_top), bottom: length(margin_bottom) },
        ..Default::default()
    }
}

/// Margin collapsing changes where boxes are placed, but `Layout::margin` is each box's own margin
#[test]
fn layout_margin_excludes_collapsed_margins() {
    let mut taffy = new_test_tree();
    let inner = taffy.new_leaf(block(13.0, 20.0, length(10.0))).unwrap();
    let outer = taffy.new_with_children(block(8.0, 5.0, auto()), &[inner]).unwrap();
    let sibling = taffy.new_leaf(block(30.0, 0.0, length(10.0))).unwrap();
    let root = taffy
        .new_with_children(
            Style {
                display: Display::FlowRoot,
                size: Size { width: length(100.0), height: auto() },
                ..Default::default()
            },
            &[outer, sibling],
        )
        .unwrap();

    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    // The inner box's margins collapse through the outer box's edges
    let outer_layout = taffy.layout(outer).unwrap();
    assert_eq!(outer_layout.location.y, 13.0);
    assert_eq!(outer_layout.size.height, 10.0);
    assert_eq!(outer_layout.margin.top, 8.0);
    assert_eq!(outer_layout.margin.bottom, 5.0);

    let inner_layout = taffy.layout(inner).unwrap();
    assert_eq!(inner_layout.location.y, 0.0);
    assert_eq!(inner_layout.margin.top, 13.0);
    assert_eq!(inner_layout.margin.bottom, 20.0);

    // The sibling is placed after the largest of the adjoining margins (5, 20, 30)
    let sibling_layout = taffy.layout(sibling).unwrap();
    assert_eq!(sibling_layout.location.y, 53.0);
    assert_eq!(sibling_layout.margin.top, 30.0);
}

/// Browsers agree on this rule: <https://github.com/w3c/csswg-drafts/issues/12218>
#[test]
fn a_last_bottom_margin_leaves_a_block_that_ends_with_its_content() {
    // (max-height, min-height, own bottom margin), (height, position of the next box)
    for ((max, min, own), (height, next)) in [
        // Shortened: only the box's own margin follows it
        ((length(50.0), auto(), 0.0), (50.0, 50.0)),
        ((length(50.0), auto(), 5.0), (50.0, 55.0)),
        // `min-height` wins over `max-height`, but the content still doesn't decide the height
        ((length(50.0), length(60.0), 0.0), (60.0, 60.0)),
        ((auto(), length(110.0), 0.0), (110.0, 110.0)),
        // As high as its content: the margins collapse
        ((length(50.0), length(100.0), 0.0), (100.0, 130.0)),
        ((auto(), length(100.0), 0.0), (100.0, 130.0)),
        ((length(100.0), auto(), 0.0), (100.0, 130.0)),
        ((length(150.0), auto(), 5.0), (100.0, 130.0)),
        ((auto(), auto(), 5.0), (100.0, 130.0)),
    ] {
        let mut taffy = new_test_tree();
        let inner = taffy.new_leaf(block(0.0, 30.0, length(100.0))).unwrap();
        let mut style = block(0.0, own, auto());
        style.max_size.height = max;
        style.min_size.height = min;
        let outer = taffy.new_with_children(style, &[inner]).unwrap();
        let sibling = taffy.new_leaf(block(0.0, 0.0, length(10.0))).unwrap();
        let root = Style {
            display: Display::FlowRoot,
            size: Size { width: length(100.0), height: auto() },
            ..Default::default()
        };
        let root = taffy.new_with_children(root, &[outer, sibling]).unwrap();

        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

        let case = format!("max {max:?} min {min:?} own {own}");
        assert_eq!(taffy.layout(outer).unwrap().size.height, height, "{case}");
        assert_eq!(taffy.layout(sibling).unwrap().location.y, next, "{case}");
        assert_eq!(taffy.layout(root).unwrap().size.height, next + 10.0, "{case}");
    }
}

/// Padding can make the block higher than `max-height`, and `aspect-ratio` higher than its content
#[test]
fn a_last_bottom_margin_with_padding_and_aspect_ratio() {
    let next = |style: Style, child_height: f32| {
        let mut taffy = new_test_tree();
        let mut child = block(0.0, 30.0, length(child_height));
        child.display = Display::FlowRoot;
        let inner = taffy.new_leaf(child).unwrap();
        let outer = taffy.new_with_children(style, &[inner]).unwrap();
        let sibling = taffy.new_leaf(block(0.0, 0.0, length(10.0))).unwrap();
        let root = Style {
            display: Display::FlowRoot,
            size: Size { width: length(100.0), height: auto() },
            ..Default::default()
        };
        let root = taffy.new_with_children(root, &[outer, sibling]).unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        taffy.layout(sibling).unwrap().location.y
    };
    let mut padded = block(0.0, 0.0, auto());
    padded.padding.top = length(10.0);
    padded.max_size.height = length(5.0);
    assert_eq!(next(padded, 0.0), 40.0);
    let mut square = block(0.0, 0.0, auto());
    square.aspect_ratio = Some(1.0);
    assert_eq!(next(square, 20.0), 100.0);
}

/// Percentage margins count as zero in the intrinsic width of a shrink-to-fit block, and are
/// fractions of the result (css-sizing-3, 5.2.1)
#[test]
#[cfg(feature = "float_layout")]
fn percentage_margins_do_not_widen_a_shrink_to_fit_block() {
    use taffy::Float;
    let widths = |margin: LengthPercentageAuto, float: Float| {
        let mut taffy: TaffyTree<()> = TaffyTree::new();
        let margin = Rect { left: margin, ..Rect::zero() };
        let size = Size { width: length(60.0), height: length(10.0) };
        let child =
            taffy.new_leaf(Style { display: Display::Block, float, size, margin, ..Default::default() }).unwrap();
        let style = Style { display: Display::Block, float: Float::Left, ..Default::default() };
        let shrink_to_fit = taffy.new_with_children(style, &[child]).unwrap();
        let size = Size { width: length(400.0), height: auto() };
        let style = Style { display: Display::Block, size, ..Default::default() };
        let root = taffy.new_with_children(style, &[shrink_to_fit]).unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        (taffy.layout(shrink_to_fit).unwrap().size.width, taffy.layout(child).unwrap().location.x)
    };
    for float in [Float::None, Float::Left] {
        assert_eq!(widths(length(20.0), float), (80.0, 20.0));
        assert_eq!(widths(percent(0.1), float), (60.0, 6.0));
        assert_eq!(widths(percent(-1.0), float), (60.0, -60.0));
    }
}
