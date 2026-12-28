//! Sizing keywords in the `min_size` and `max_size` of children of block containers and of absolutely
//! positioned boxes. The fixtures cover what Chrome does. These are the cases where it differs from the
//! web platform tests (keywords in the block axis), and the number of measurements.
#[cfg(all(test, feature = "block_layout", feature = "flexbox", feature = "grid", feature = "float_layout"))]
mod min_max_sizing_keywords {
    use taffy::prelude::*;
    use taffy::{BoxSizing, Float, TaffyTree};
    use taffy_test_helpers::{TestNodeContext, WritingMode, new_test_tree, test_measure_function};

    /// Text with a min-content width of 20px, a max-content width of 80px and a line height of 10px
    fn text() -> TestNodeContext {
        TestNodeContext::ahem_text("HH\u{200b}HH\u{200b}HH\u{200b}HH".into(), WritingMode::Horizontal)
    }

    /// The ways to lay out a child that support the keywords
    fn kinds() -> [Style; 3] {
        [
            Style { display: Display::Block, ..Default::default() },
            Style { display: Display::Block, float: Float::Left, ..Default::default() },
            Style { display: Display::Block, position: Position::Absolute, ..Default::default() },
        ]
    }

    fn width(width: Dimension) -> Size<Dimension> {
        Size { width, height: auto() }
    }

    fn height(height: Dimension) -> Size<Dimension> {
        Size { width: auto(), height }
    }

    /// Lay out a text child in a containing block of 60px by 100px
    fn layout(style: Style) -> (TaffyTree<TestNodeContext>, NodeId) {
        let mut taffy = new_test_tree();
        let child = taffy.new_leaf_with_context(style, text()).unwrap();
        let container = Style {
            display: Display::Block,
            position: Position::Relative,
            size: Size { width: length(60.0), height: length(100.0) },
            ..Default::default()
        };
        let root = taffy.new_with_children(container, &[child]).unwrap();
        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        (taffy, child)
    }

    fn size(style: Style) -> Size<f32> {
        let (taffy, child) = layout(style);
        taffy.layout(child).unwrap().size
    }

    fn measure_count(style: Style) -> usize {
        let (taffy, child) = layout(style);
        taffy.get_node_context(child).unwrap().count
    }

    #[test]
    fn widths() {
        let (min, max) = (Dimension::min_content(), Dimension::max_content());
        let (fit, stretch) = (Dimension::fit_content(), Dimension::stretch());
        for kind in kinds() {
            for (size_width, min_width, max_width, wanted) in [
                (length(10.0), min, auto(), 20.0),
                (length(10.0), max, auto(), 80.0),
                (length(10.0), fit, auto(), 60.0),
                (length(10.0), stretch, auto(), 60.0),
                (length(200.0), auto(), min, 20.0),
                (length(200.0), auto(), max, 80.0),
                (length(200.0), auto(), fit, 60.0),
                (length(200.0), auto(), stretch, 60.0),
                (auto(), auto(), min, 20.0),
                (max, auto(), stretch, 60.0),
                // The minimum wins
                (length(200.0), max, length(15.0), 80.0),
                (length(10.0), length(30.0), min, 30.0),
                (length(10.0), max, min, 80.0),
                // Not supported
                (length(10.0), Dimension::fit_content_px(50.0), auto(), 10.0),
            ] {
                let style = Style {
                    size: width(size_width),
                    min_size: width(min_width),
                    max_size: width(max_width),
                    ..kind.clone()
                };
                assert_eq!(size(style.clone()).width, wanted, "{style:?}");
                // The keywords include the padding, the lengths in a content box do not
                let is_length = size_width == length(10.0) && min_width == length(30.0);
                let padded = |box_sizing| Style {
                    padding: Rect { left: length(5.0), right: length(2.0), top: zero(), bottom: zero() },
                    box_sizing,
                    ..style.clone()
                };
                if !is_length && ![min_width, max_width].iter().any(|limit| [fit, stretch].contains(limit)) {
                    let wanted = if min_width == Dimension::fit_content_px(50.0) { 10.0 } else { wanted + 7.0 };
                    assert_eq!(size(padded(BoxSizing::BorderBox)).width, wanted, "{style:?}");
                }
            }
        }
    }

    #[test]
    fn heights() {
        let (content, stretch) = (Dimension::max_content(), Dimension::stretch());
        for kind in kinds() {
            // The text is 20px tall in 60px
            for (size_height, min_height, max_height, wanted) in [
                (length(0.0), content, auto(), 20.0),
                (length(0.0), Dimension::fit_content(), auto(), 20.0),
                (length(50.0), auto(), Dimension::min_content(), 20.0),
                (length(0.0), stretch, auto(), 100.0),
                (length(200.0), auto(), stretch, 100.0),
                (auto(), stretch, auto(), 100.0),
                (auto(), auto(), stretch, 20.0),
                // The minimum wins
                (auto(), content, length(5.0), 20.0),
                (length(50.0), content, length(5.0), 20.0),
                (length(50.0), length(30.0), content, 30.0),
                (length(50.0), stretch, length(5.0), 100.0),
            ] {
                let style = Style {
                    size: Size { width: length(60.0), height: size_height },
                    min_size: height(min_height),
                    max_size: height(max_height),
                    ..kind.clone()
                };
                assert_eq!(size(style.clone()).height, wanted, "{style:?}");
            }
        }
    }

    /// The root node's `stretch` min and max sizes resolve against the available space (the viewport)
    #[test]
    fn root_stretch() {
        for display in [Display::Block, Display::Flex, Display::Grid] {
            let mut taffy = new_test_tree();
            let child = taffy
                .new_leaf(Style { size: Size { width: length(500.0), height: length(50.0) }, ..Default::default() })
                .unwrap();
            let style = Style {
                display,
                min_size: Size { width: auto(), height: Dimension::stretch() },
                max_size: Size { width: Dimension::stretch(), height: auto() },
                ..Default::default()
            };
            let root = taffy.new_with_children(style.clone(), &[child]).unwrap();

            let viewport = Size { width: AvailableSpace::Definite(300.0), height: AvailableSpace::Definite(200.0) };
            taffy.compute_layout_with_measure(root, viewport, test_measure_function).unwrap();
            assert_eq!(taffy.layout(root).unwrap().size, Size { width: 300.0, height: 200.0 }, "{display:?}");

            // The keywords behave as the initial value if the available space is indefinite
            taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
            assert_eq!(taffy.layout(root).unwrap().size, Size { width: 500.0, height: 50.0 }, "{display:?}");
        }
    }

    /// Each content-based limit measures a box of known width once
    #[test]
    fn each_width_limit_measures_once() {
        let base = Style { size: width(length(50.0)), ..kinds()[0].clone() };
        let count = |min, max| measure_count(Style { min_size: width(min), max_size: width(max), ..base.clone() });
        let (min, max, stretch) = (Dimension::min_content(), Dimension::max_content(), Dimension::stretch());
        let baseline = count(auto(), auto());
        assert_eq!(count(length(10.0), length(200.0)), baseline);
        assert_eq!(count(stretch, stretch), baseline);
        assert_eq!(count(min, auto()), baseline + 1);
        assert_eq!(count(min, max), baseline + 2);
    }

    /// The number of times that the text in `depth` nested boxes with the style is measured
    fn nested_count(style: &Style, depth: usize) -> usize {
        let mut taffy = new_test_tree();
        let leaf = taffy.new_leaf_with_context(Style::default(), text()).unwrap();
        let mut node = leaf;
        for _ in 0..depth {
            node = taffy.new_with_children(style.clone(), &[node]).unwrap();
        }
        let container = Style { size: width(length(60.0)), display: Display::Block, ..Default::default() };
        let root = taffy.new_with_children(container, &[node]).unwrap();
        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        taffy.get_node_context(leaf).unwrap().count
    }

    /// Each box keeps its cached measurements, as it is measured and laid out in a single `SizingMode`
    #[cfg(debug_assertions)]
    #[test]
    fn limited_boxes_have_one_sizing_mode() {
        let (min, max, stretch) = (Dimension::min_content(), Dimension::max_content(), Dimension::stretch());
        for kind in kinds() {
            for size in [Size::auto(), width(max), Size { width: length(10.0), height: length(5.0) }] {
                for (min_size, max_size) in [(width(min), width(stretch)), (height(max), height(stretch))] {
                    let style = Style { size, min_size, max_size, ..kind.clone() };
                    let evictions = taffy::cache_mode_change_evictions();
                    nested_count(&style, 3);
                    assert_eq!(taffy::cache_mode_change_evictions(), evictions, "{style:?}");
                }
            }
        }
    }

    #[test]
    fn nested_limits_do_not_multiply_measurements() {
        let (min, max) = (Dimension::min_content(), Dimension::max_content());
        for kind in kinds() {
            for display in [Display::Block, Display::Flex, Display::Grid] {
                for (size, min_size, max_size) in [
                    (width(length(10.0)), width(max), width(min)),
                    (Size::auto(), width(Dimension::fit_content()), Size::auto()),
                    (Size { width: length(10.0), height: length(0.0) }, Size { width: min, height: max }, width(max)),
                ] {
                    let style = Style { display, size, min_size, max_size, ..kind.clone() };
                    let count = nested_count(&style, 20);
                    assert!(count < 100, "{count} measurements in {style:?}");
                }
            }
        }
    }
}
