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
                (length(10.0), Dimension::fit_content_px(50.0), auto(), 50.0),
                (length(200.0), auto(), Dimension::fit_content_percent(0.5), 30.0),
                (length(200.0), auto(), Dimension::fit_content_px(5.0), 20.0),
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
                    // The argument of `fit-content(...)` includes the padding
                    let wanted = if [50.0, 30.0].contains(&wanted) { wanted } else { wanted + 7.0 };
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

    /// Containers of 60px by 100px that do not stretch their items
    fn item_containers() -> [Style; 4] {
        let base = Style {
            size: Size { width: length(60.0), height: length(100.0) },
            align_items: AlignItems::START,
            justify_items: AlignItems::START,
            ..Default::default()
        };
        [
            Style { display: Display::Flex, ..base.clone() },
            Style { display: Display::Flex, flex_direction: FlexDirection::Column, ..base.clone() },
            Style { display: Display::Flex, flex_direction: FlexDirection::ColumnReverse, ..base.clone() },
            Style {
                display: Display::Grid,
                grid_template_columns: vec![length(60.0)].into(),
                grid_template_rows: vec![length(100.0)].into(),
                ..base
            },
        ]
    }

    /// Lay out a text item, and return its size and the number of times that it was measured
    fn item(container: &Style, style: Style) -> (Size<f32>, usize) {
        let mut taffy = new_test_tree();
        let child = taffy.new_leaf_with_context(style, text()).unwrap();
        let root = taffy.new_with_children(container.clone(), &[child]).unwrap();
        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        (taffy.layout(child).unwrap().size, taffy.get_node_context(child).unwrap().count)
    }

    #[test]
    fn flex_and_grid_items() {
        let (min, max) = (Dimension::min_content(), Dimension::max_content());
        let (fit, stretch) = (Dimension::fit_content(), Dimension::stretch());
        for container in item_containers() {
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
                (auto(), min, length(15.0), 20.0),
                (length(200.0), max, length(15.0), 80.0),
                (length(10.0), length(30.0), min, 30.0),
                (length(10.0), Dimension::fit_content_px(50.0), auto(), 50.0),
                (length(200.0), auto(), Dimension::fit_content_percent(0.5), 30.0),
            ] {
                let style = Style {
                    size: width(size_width),
                    min_size: width(min_width),
                    max_size: width(max_width),
                    flex_shrink: 0.0,
                    ..Default::default()
                };
                assert_eq!(item(&container, style.clone()).0.width, wanted, "{style:?} in {container:?}");
            }
            // The text is 20px tall in 60px
            for (size_height, min_height, max_height, wanted) in [
                (length(0.0), min, auto(), 20.0),
                (length(0.0), fit, auto(), 20.0),
                (length(50.0), auto(), max, 20.0),
                (length(0.0), stretch, auto(), 100.0),
                (length(200.0), auto(), stretch, 100.0),
                (auto(), stretch, auto(), 100.0),
                (auto(), auto(), stretch, 20.0),
                (auto(), min, length(5.0), 20.0),
                (length(50.0), length(30.0), min, 30.0),
                (length(50.0), stretch, length(5.0), 100.0),
            ] {
                let style = Style {
                    size: Size { width: length(60.0), height: size_height },
                    min_size: height(min_height),
                    max_size: height(max_height),
                    flex_shrink: 0.0,
                    ..Default::default()
                };
                assert_eq!(item(&container, style.clone()).0.height, wanted, "{style:?} in {container:?}");
            }
        }
    }

    /// `stretch` and lengths need no measurement of an item, and each other keyword at most one
    #[test]
    fn items_are_measured_once_for_each_limit() {
        for container in item_containers() {
            let base = Style { size: Size { width: length(50.0), height: length(5.0) }, ..Default::default() };
            let count = |min: Dimension, max: Dimension| {
                item(&container, Style { min_size: width(min), max_size: width(max), ..base.clone() }).1
            };
            let (min, max, stretch) = (Dimension::min_content(), Dimension::max_content(), Dimension::stretch());
            let baseline = count(length(10.0), length(200.0));
            assert_eq!(count(stretch, stretch), baseline, "{container:?}");
            assert!(count(min, length(200.0)) <= baseline + 1, "{container:?}");
            assert!(count(min, max) <= baseline + 2, "{container:?}");
        }
    }

    /// The width of a horizontal stacking axis is known only after a first pass, in which `stretch` is not
    #[cfg(feature = "grid_lanes")]
    #[test]
    fn stretch_in_an_indefinite_stacking_axis() {
        let layout = |min_width: Dimension| {
            let mut taffy = new_test_tree();
            let first = Style { min_size: width(min_width), ..Default::default() };
            let first = taffy.new_leaf(first).unwrap();
            let next = taffy.new_leaf(Style { size: width(length(30.0)), ..Default::default() }).unwrap();
            let container = Style {
                display: Display::GridLanes,
                grid_template_rows: vec![length(20.0)].into(),
                ..Default::default()
            };
            let root = taffy.new_with_children(container, &[first, next]).unwrap();
            taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
            [first, next].map(|node| (taffy.layout(node).unwrap().location, taffy.layout(node).unwrap().size))
        };
        assert_eq!(layout(Dimension::stretch()), layout(percent(1.0)));
    }

    /// The height of the content is that of the flex base size
    #[test]
    fn content_height_limits_are_measured_with_the_flex_base_size() {
        let column = Style { display: Display::Flex, flex_direction: FlexDirection::Column, ..Default::default() };
        for available_height in [AvailableSpace::MinContent, AvailableSpace::MaxContent, AvailableSpace::Definite(5.0)]
        {
            let count = |min_height: Dimension| {
                let mut taffy = new_test_tree();
                let style = Style { min_size: height(min_height), ..Default::default() };
                let child = taffy.new_leaf_with_context(style, text()).unwrap();
                let root = taffy.new_with_children(column.clone(), &[child]).unwrap();
                let space = Size { width: AvailableSpace::Definite(60.0), height: available_height };
                taffy.compute_layout_with_measure(root, space, test_measure_function).unwrap();
                taffy.get_node_context(child).unwrap().count
            };
            assert_eq!(count(Dimension::max_content()), count(length(5.0)), "{available_height:?}");
        }
    }

    /// The styles of a container and of the items in it, which are containers of this kind themselves
    fn nested_containers() -> Vec<Style> {
        let flex = Style { display: Display::Flex, ..Default::default() };
        let column = Style { flex_direction: FlexDirection::Column, ..flex.clone() };
        let grid = Style { display: Display::Grid, ..Default::default() };
        vec![
            flex.clone(),
            Style { flex_wrap: FlexWrap::Wrap, ..flex.clone() },
            Style { align_items: AlignItems::BASELINE, ..flex.clone() },
            Style { align_items: AlignItems::BASELINE, flex_wrap: FlexWrap::Wrap, ..flex.clone() },
            Style { align_items: AlignItems::START, flex_direction: FlexDirection::RowReverse, ..flex },
            column.clone(),
            Style { flex_wrap: FlexWrap::Wrap, align_items: AlignItems::START, ..column },
            grid.clone(),
            Style { align_items: AlignItems::BASELINE, justify_items: AlignItems::START, ..grid.clone() },
            Style {
                align_items: AlignItems::BASELINE,
                grid_template_columns: vec![auto(), auto()].into(),
                ..grid.clone()
            },
            Style {
                grid_template_columns: vec![min_content()].into(),
                grid_template_rows: vec![fr(1.0)].into(),
                ..grid
            },
        ]
    }

    fn nested_limits() -> Vec<(Size<Dimension>, Size<Dimension>, Size<Dimension>)> {
        let (min, max) = (Dimension::min_content(), Dimension::max_content());
        let (fit, stretch) = (Dimension::fit_content(), Dimension::stretch());
        let both = |dimension| Size { width: dimension, height: dimension };
        vec![
            (width(length(10.0)), width(max), width(min)),
            (Size::auto(), width(fit), Size::auto()),
            (both(length(0.0)), both(min), Size::auto()),
            (both(length(0.0)), both(max), both(min)),
            (both(length(90.0)), Size::auto(), both(max)),
            (both(length(90.0)), both(min), both(stretch)),
            (Size::auto(), both(stretch), both(fit)),
            (height(length(0.0)), height(min), width(max)),
            (Size::auto(), width(Dimension::fit_content_percent(0.5)), height(min)),
            (Size::auto(), width(fit), Size { width: max, height: length(70.0) }),
            (height(length(0.0)), Size { width: fit, height: min }, width(min)),
            (Size::auto(), Size { width: max, height: stretch }, Size::auto()),
            (height(length(0.0)), height(stretch), Size::auto()),
            (both(min), both(max), both(stretch)),
        ]
    }

    #[cfg(debug_assertions)]
    #[test]
    fn limited_items_have_one_sizing_mode() {
        for container in nested_containers() {
            for (size, min_size, max_size) in nested_limits() {
                let style = Style { size, min_size, max_size, ..container.clone() };
                let evictions = taffy::cache_mode_change_evictions();
                nested_items(&style, 3);
                assert_eq!(taffy::cache_mode_change_evictions(), evictions, "{style:?}");
            }
        }
    }

    /// The number of times that the text in `depth` nested containers with the style is measured, where each of them
    /// has a second item
    fn nested_items(style: &Style, depth: usize) -> usize {
        let mut taffy = new_test_tree();
        let leaf = taffy.new_leaf_with_context(Style::default(), text()).unwrap();
        let mut node = leaf;
        for _ in 0..depth {
            let limits = Style { size: Size::auto(), ..style.clone() };
            let sibling = taffy.new_leaf_with_context(limits, text()).unwrap();
            let tall = Size { width: length(5.0), height: length(150.0) };
            let tall = taffy.new_leaf(Style { size: tall, ..Default::default() }).unwrap();
            node = taffy.new_with_children(style.clone(), &[node, sibling, tall]).unwrap();
        }
        let container = Style { size: width(length(60.0)), display: Display::Block, ..Default::default() };
        let root = taffy.new_with_children(container, &[node]).unwrap();
        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        taffy.get_node_context(leaf).unwrap().count
    }

    /// The available height does not multiply the measurements of items aligned by their baselines
    #[test]
    fn nested_baseline_aligned_grids_take_polynomial_time() {
        let both = |dimension| Size { width: dimension, height: dimension };
        let style = Style {
            display: Display::Grid,
            align_items: AlignItems::BASELINE,
            grid_template_columns: vec![auto(), auto()].into(),
            size: both(length(0.0)),
            min_size: both(Dimension::max_content()),
            max_size: both(Dimension::min_content()),
            ..Default::default()
        };
        for depth in [7, 10, 13] {
            let count = nested_items(&style, depth);
            assert!(count < 1000, "{count} measurements at depth {depth}");
        }
    }

    /// Twice the time per level would be 30 million times that of a single one
    #[test]
    fn nested_limited_items_take_polynomial_time() {
        let auto_columns = Style::DEFAULT.grid_template_columns;
        for container in nested_containers() {
            // `TaffyTree` caches the measurements for each parent height, even if no percentage depends on it. For
            // items aligned by their baselines these are too many. (A tree can leave that height out of its keys.)
            if container.align_items == AlignItems::BASELINE && container.grid_template_columns != auto_columns {
                continue;
            }
            for (size, min_size, max_size) in nested_limits() {
                let style = Style { size, min_size, max_size, ..container.clone() };
                // Fail before the exponential time gets out of hand
                for depth in [10, 13, 16, 19, 22, 25] {
                    let start = std::time::Instant::now();
                    let count = nested_items(&style, depth);
                    assert!(count < 2000, "{count} measurements in {style:?}");
                    assert!(start.elapsed().as_secs() < 5, "{:?} for {style:?}", start.elapsed());
                }
            }
        }
    }
}
