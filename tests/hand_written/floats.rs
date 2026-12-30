#![cfg(feature = "float_layout")]
use taffy::geometry::Point;
use taffy::prelude::*;
use taffy::style::{Clear, Direction, Float};
use taffy_test_helpers::new_test_tree;

/// Regression test for <https://wpt.live/css/CSS2/floats-clear/floats-146.xht>
///
/// A right float placed after two left floats must not be placed higher than the
/// outer top of the earlier floats (CSS2 float rule 5). This scenario previously
/// panicked in `FloatContext::subdivide_segment` when the float's end coincided
/// with an existing segment boundary due to floating point imprecision.
#[test]
fn float_no_higher_than_earlier_floats() {
    let mut taffy = new_test_tree();

    let block = |width: f32, height: f32, float: Float| Style {
        display: Display::Block,
        float,
        size: Size { width: length(width), height: length(height) },
        ..Default::default()
    };

    // Spacer block advancing the flow position to a fractional y offset (43.2)
    let spacer = taffy.new_leaf(block(400.0, 43.2, Float::None)).unwrap();
    let float_a = taffy.new_leaf(block(258.0, 42.0, Float::Left)).unwrap();
    let float_b = taffy.new_leaf(block(298.0, 42.0, Float::Left)).unwrap();
    let float_c = taffy.new_leaf(block(98.0, 42.0, Float::Right)).unwrap();

    let root = taffy
        .new_with_children(
            Style {
                display: Display::Block,
                size: Size { width: length(400.0), height: auto() },
                ..Default::default()
            },
            &[spacer, float_a, float_b, float_c],
        )
        .unwrap();

    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    let layout_a = taffy.layout(float_a).unwrap();
    let layout_b = taffy.layout(float_b).unwrap();
    let layout_c = taffy.layout(float_c).unwrap();

    // A is placed below the spacer
    assert_eq!(layout_a.location, Point { x: 0.0, y: 43.0 });
    // B does not fit next to A, so is placed below it
    assert_eq!(layout_b.location, Point { x: 0.0, y: 85.0 });
    // C must not be placed higher than B (it fits next to B on the right)
    assert_eq!(layout_c.location, Point { x: 302.0, y: 85.0 });
}

/// Regression test for <https://wpt.live/css/CSS2/floats-clear/margin-collapse-033.xht>
///
/// Floats that occupy no horizontal space (e.g. a zero-width float) still affect
/// `clear`: a cleared block must be placed past the bottom of all floats on the
/// relevant side, regardless of their width.
#[test]
fn clear_past_zero_width_float() {
    let mut taffy = new_test_tree();

    // float: left with auto width resolving to 0
    let floated = taffy
        .new_leaf(Style {
            display: Display::Block,
            float: Float::Left,
            size: Size { width: auto(), height: length(1.0) },
            ..Default::default()
        })
        .unwrap();
    let cleared = taffy.new_leaf(Style { display: Display::Block, clear: Clear::Left, ..Default::default() }).unwrap();
    let sibling = taffy
        .new_leaf(Style {
            display: Display::Block,
            margin: Rect { top: length(99.0), ..Rect::zero() },
            ..Default::default()
        })
        .unwrap();

    let container = taffy
        .new_with_children(
            Style {
                display: Display::Block,
                size: Size { width: length(100.0), height: auto() },
                ..Default::default()
            },
            &[floated, cleared, sibling],
        )
        .unwrap();
    let root = taffy.new_with_children(Style { display: Display::Block, ..Default::default() }, &[container]).unwrap();

    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    // The cleared (self-collapsing) block is placed below the float (y=1). Its clearance
    // prevents the sibling's 99px margin from collapsing with preceding margins, so the
    // container's height is 1 + 99 = 100.
    assert_eq!(taffy.layout(container).unwrap().size.height, 100.0);
}

fn float_block(width: f32, height: f32, float: Float) -> Style {
    Style {
        display: Display::Block,
        float,
        size: Size { width: length(width), height: length(height) },
        ..Default::default()
    }
}

fn root_style(width: f32) -> Style {
    Style { display: Display::Block, size: Size { width: length(width), height: auto() }, ..Default::default() }
}

/// Regression test for <https://wpt.live/css/CSS2/floats/floats-rule3-outside-left-001.xht>
///
/// CSS2 float rule 7: a float that is wider than its containing block and has no other
/// float beside it may overflow the containing block's edge rather than being pushed down.
#[test]
fn oversized_float_overflows_containing_block() {
    let mut taffy = new_test_tree();

    let float_a = taffy.new_leaf(float_block(150.0, 50.0, Float::Left)).unwrap();
    let root = taffy.new_with_children(root_style(100.0), &[float_a]).unwrap();

    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    assert_eq!(taffy.layout(float_a).unwrap().location, Point { x: 0.0, y: 0.0 });
}

/// CSS2 float rules 3 & 7: a float with another float beside it must not overlap that float
/// (rule 3) nor extend past the containing block's opposite edge (rule 7) - it must move down.
#[test]
fn float_beside_existing_float_moves_down_instead_of_overflowing() {
    let mut taffy = new_test_tree();

    // Rule 3: an opposite-direction float that doesn't fit must move down, not overlap
    let left = taffy.new_leaf(float_block(60.0, 50.0, Float::Left)).unwrap();
    let right = taffy.new_leaf(float_block(60.0, 50.0, Float::Right)).unwrap();
    // Rule 7: a same-direction float that doesn't fit must move down, not overflow the
    // containing block's trailing edge
    let left2 = taffy.new_leaf(float_block(60.0, 50.0, Float::Left)).unwrap();

    let root = taffy.new_with_children(root_style(100.0), &[left, right, left2]).unwrap();

    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

    assert_eq!(taffy.layout(left).unwrap().location, Point { x: 0.0, y: 0.0 });
    assert_eq!(taffy.layout(right).unwrap().location, Point { x: 40.0, y: 50.0 });
    assert_eq!(taffy.layout(left2).unwrap().location, Point { x: 0.0, y: 100.0 });
}

/// Regression test for auto-margins-used-values-with-floats.tentative.html.
#[test]
fn auto_margins_include_float_avoidance_offsets() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        for (left_float_width, right_float_width) in [(0.0, 20.0), (20.0, 0.0), (20.0, 20.0), (0.0, 0.0)] {
            let mut taffy = new_test_tree();
            let left_float = taffy.new_leaf(float_block(left_float_width, 40.0, Float::Left)).unwrap();
            let right_float = taffy.new_leaf(float_block(right_float_width, 40.0, Float::Right)).unwrap();
            let auto_sides = [(true, true), (true, false), (false, true)];
            let boxes: Vec<_> = auto_sides
                .iter()
                .map(|&(left_auto, right_auto)| {
                    taffy
                        .new_leaf(Style {
                            display: Display::FlowRoot,
                            direction,
                            size: Size { width: length(40.0), height: length(10.0) },
                            margin: Rect {
                                left: if left_auto { auto() } else { zero() },
                                right: if right_auto { auto() } else { zero() },
                                top: auto(),
                                bottom: auto(),
                            },
                            ..Default::default()
                        })
                        .unwrap()
                })
                .collect();
            let children: Vec<_> = [left_float, right_float].into_iter().chain(boxes.iter().copied()).collect();
            let root = taffy
                .new_with_children(
                    Style {
                        display: Display::FlowRoot,
                        direction,
                        size: Size { width: length(100.0), height: auto() },
                        padding: Rect { left: length(5.0), right: length(5.0), top: length(5.0), bottom: length(5.0) },
                        ..Default::default()
                    },
                    &children,
                )
                .unwrap();

            taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

            for (index, (&node, &(left_auto, right_auto))) in boxes.iter().zip(&auto_sides).enumerate() {
                let layout = taffy.layout(node).unwrap();
                let free_space = 90.0 - left_float_width - right_float_width - 40.0;
                let alignment_margin = free_space / (u8::from(left_auto) + u8::from(right_auto)) as f32;
                let left_gap = if left_auto { alignment_margin } else { 0.0 };
                assert_eq!(
                    layout.location,
                    Point { x: 5.0 + left_float_width + left_gap, y: 5.0 + index as f32 * 10.0 }
                );
                assert_eq!(layout.size, Size { width: 40.0, height: 10.0 });
                assert_eq!(layout.margin.left, if left_auto { left_float_width + alignment_margin } else { 0.0 });
                assert_eq!(layout.margin.right, if right_auto { right_float_width + alignment_margin } else { 0.0 });
                assert_eq!(layout.margin.top, 0.0);
                assert_eq!(layout.margin.bottom, 0.0);
            }
        }
    }
}

#[test]
fn float_avoiding_auto_margins_in_nested_block_ignore_relative_insets_and_clearance() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut taffy = new_test_tree();
        let left_float = taffy.new_leaf(float_block(40.0, 40.0, Float::Left)).unwrap();
        let right_float = taffy.new_leaf(float_block(60.0, 40.0, Float::Right)).unwrap();
        let box_style = Style {
            display: Display::FlowRoot,
            direction,
            size: Size { width: length(40.0), height: length(10.0) },
            margin: Rect { left: auto(), right: auto(), top: zero(), bottom: zero() },
            ..Default::default()
        };
        let relative_box = taffy
            .new_leaf(Style {
                position: Position::Relative,
                inset: Rect { left: length(7.0), ..Rect::auto() },
                ..box_style.clone()
            })
            .unwrap();
        let cleared_box = taffy.new_leaf(Style { clear: Clear::Both, ..box_style }).unwrap();
        let nested = taffy
            .new_with_children(
                Style {
                    display: Display::Block,
                    direction,
                    margin: Rect { left: length(20.0), right: length(30.0), ..Rect::zero() },
                    padding: Rect { left: length(5.0), right: length(7.0), ..Rect::zero() },
                    border: Rect { left: length(3.0), right: length(5.0), ..Rect::zero() },
                    ..Default::default()
                },
                &[relative_box, cleared_box],
            )
            .unwrap();
        let root = taffy
            .new_with_children(
                Style {
                    display: Display::FlowRoot,
                    direction,
                    size: Size { width: length(200.0), height: auto() },
                    padding: Rect { left: length(10.0), right: length(10.0), top: length(10.0), bottom: length(10.0) },
                    ..Default::default()
                },
                &[left_float, right_float, nested],
            )
            .unwrap();

        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

        let relative_layout = taffy.layout(relative_box).unwrap();
        assert_eq!(relative_layout.location, Point { x: 47.0, y: 0.0 });
        assert_eq!(relative_layout.margin.left, 32.0);
        assert_eq!(relative_layout.margin.right, 38.0);
        let cleared_layout = taffy.layout(cleared_box).unwrap();
        assert_eq!(cleared_layout.location, Point { x: 43.0, y: 40.0 });
        assert_eq!(cleared_layout.margin.left, 35.0);
        assert_eq!(cleared_layout.margin.right, 35.0);
        let nested_layout = taffy.layout(nested).unwrap();
        assert_eq!(nested_layout.location, Point { x: 30.0, y: 10.0 });
        assert_eq!(nested_layout.margin.left, 20.0);
        assert_eq!(nested_layout.margin.right, 30.0);
    }
}

/// Tests for <https://github.com/DioxusLabs/taffy/issues/1456>: a box that resolves its own width
/// (a table) only goes beside a float if its laid-out width fits there.
mod table_beside_float {
    use super::*;

    /// A 300px wide container holding a left float of `float_width` followed by an auto-width
    /// table whose content is `content_width` wide. Returns the table's location and size.
    fn table_after_float(float_width: f32, content_width: f32, table_style: Style) -> (Point<f32>, Size<f32>) {
        let mut taffy = new_test_tree();
        let block = |width: f32, height: f32, float: Float| Style {
            display: Display::Block,
            float,
            size: Size { width: length(width), height: length(height) },
            ..Default::default()
        };
        let float = taffy.new_leaf(block(float_width, 25.0, Float::Left)).unwrap();
        let cell = taffy.new_leaf(block(content_width, 20.0, Float::None)).unwrap();
        let table = taffy
            .new_with_children(Style { display: Display::Block, item_is_table: true, ..table_style }, &[cell])
            .unwrap();
        let root = taffy
            .new_with_children(
                Style {
                    display: Display::Block,
                    size: Size { width: length(300.0), height: auto() },
                    ..Default::default()
                },
                &[float, table],
            )
            .unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        let layout = taffy.layout(table).unwrap();
        (layout.location, layout.size)
    }

    #[test]
    fn table_wider_than_slot_moves_below_float() {
        let (location, size) = table_after_float(270.0, 50.0, Style::default());
        assert_eq!(location, Point { x: 0.0, y: 25.0 });
        assert_eq!(size.width, 50.0);
    }

    #[test]
    fn table_wider_than_zero_width_slot_moves_below_float() {
        let (location, _) = table_after_float(300.0, 50.0, Style::default());
        assert_eq!(location, Point { x: 0.0, y: 25.0 });
    }

    #[test]
    fn table_that_fits_stays_beside_float() {
        let (location, size) = table_after_float(250.0, 50.0, Style::default());
        assert_eq!(location, Point { x: 250.0, y: 0.0 });
        assert_eq!(size.width, 50.0);
    }
}

#[test]
fn content_slot_after_last_float_segment_is_below_floats() {
    use taffy::compute::BlockFormattingContext;
    use taffy::style::FloatDirection;

    let mut formatting_context = BlockFormattingContext::new();
    let mut floats = formatting_context.root_block_context();
    floats.set_width(200.0);
    floats.place_floated_box(1, Size { width: 40.0, height: 40.0 }, 0.0, FloatDirection::Left, Clear::None, false);

    let beside = floats.find_content_slot(0.0, 16.0, Clear::None, None);
    assert_eq!((beside.x, beside.y, beside.width), (40.0, 0.0, 160.0));

    let after_last = floats.find_content_slot(0.0, 16.0, Clear::None, beside.segment_id);
    assert_eq!(after_last.segment_id, None);
    assert_eq!((after_last.x, after_last.y, after_last.width), (0.0, 40.0, 200.0));
}

/// Regression test for <https://wpt.live/css/CSS2/floats-clear/floats-039.xht>
///
/// A block-level replaced element must not overlap floats: like a box that establishes a
/// block formatting context, it sits beside a float if it fits and moves below it otherwise.
mod replaced_avoids_floats {
    use super::*;

    fn replaced_after_float(replaced_width: f32) -> Point<f32> {
        let mut taffy = new_test_tree();

        let floated = taffy
            .new_leaf(Style {
                display: Display::Block,
                float: Float::Left,
                size: Size { width: length(100.0), height: length(100.0) },
                ..Default::default()
            })
            .unwrap();
        let replaced = taffy
            .new_leaf(Style {
                display: Display::Block,
                item_is_replaced: true,
                size: Size { width: length(replaced_width), height: length(50.0) },
                ..Default::default()
            })
            .unwrap();
        let root = taffy
            .new_with_children(
                Style {
                    display: Display::Block,
                    size: Size { width: length(200.0), height: auto() },
                    ..Default::default()
                },
                &[floated, replaced],
            )
            .unwrap();

        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        taffy.layout(replaced).unwrap().location
    }

    #[test]
    fn replaced_that_fits_sits_beside_float() {
        assert_eq!(replaced_after_float(50.0), Point { x: 100.0, y: 0.0 });
    }

    #[test]
    fn replaced_wider_than_slot_moves_below_float() {
        assert_eq!(replaced_after_float(150.0), Point { x: 0.0, y: 100.0 });
    }
}

/// A block that takes part in the block formatting context of an ancestor places its floats in that
/// context, and flows around the ones that are already there. Neither is part of the cached result.
mod cache {
    use super::*;

    fn block(height: f32) -> Style {
        Style { display: Display::Block, size: Size { width: auto(), height: length(height) }, ..Default::default() }
    }

    /// The base size and the automatic minimum size of a column flex item are two measurements of the
    /// item, and the block that holds the float has the same inputs in both.
    #[test]
    #[cfg(feature = "flexbox")]
    fn flex_item_contains_a_nested_float_in_every_measurement() {
        let mut taffy = new_test_tree();

        let spacer = taffy.new_leaf(block(10.0)).unwrap();
        let floated = taffy.new_leaf(float_block(50.0, 100.0, Float::Left)).unwrap();
        let auto_block = Style { display: Display::Block, ..Default::default() };
        let wrapper = taffy.new_with_children(auto_block.clone(), &[spacer, floated]).unwrap();
        let item = taffy.new_with_children(auto_block, &[wrapper]).unwrap();
        let root = taffy
            .new_with_children(
                Style {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    size: Size { width: length(100.0), height: length(60.0) },
                    ..Default::default()
                },
                &[item],
            )
            .unwrap();

        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();

        assert_eq!(taffy.layout(item).unwrap().size.height, 110.0);
    }

    #[test]
    fn a_clean_block_places_its_float_again() {
        let mut taffy = new_test_tree();

        let first = taffy.new_leaf(block(10.0)).unwrap();
        let floated = taffy.new_leaf(float_block(50.0, 100.0, Float::Left)).unwrap();
        let wrapper =
            taffy.new_with_children(Style { display: Display::Block, ..Default::default() }, &[floated]).unwrap();
        let after = taffy
            .new_leaf(Style {
                overflow: Point { x: taffy::Overflow::Hidden, y: taffy::Overflow::Hidden },
                ..block(20.0)
            })
            .unwrap();
        let root = taffy.new_with_children(root_style(200.0), &[first, wrapper, after]).unwrap();

        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        assert_eq!(taffy.layout(after).unwrap().location, Point { x: 50.0, y: 10.0 });

        taffy.set_style(first, block(20.0)).unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        assert_eq!(taffy.layout(after).unwrap().location, Point { x: 50.0, y: 20.0 });

        // The block that holds the float has no cached layout, but must still pass changes on
        taffy.set_style(floated, float_block(70.0, 100.0, Float::Left)).unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        assert_eq!(taffy.layout(after).unwrap().location, Point { x: 70.0, y: 20.0 });
    }

    #[test]
    fn a_clean_block_notices_the_floats_beside_it() {
        let mut taffy = new_test_tree();

        let floated = taffy.new_leaf(float_block(50.0, 10.0, Float::Left)).unwrap();
        let spacer = taffy.new_leaf(block(20.0)).unwrap();
        let content = taffy
            .new_leaf(Style {
                overflow: Point { x: taffy::Overflow::Hidden, y: taffy::Overflow::Hidden },
                ..block(20.0)
            })
            .unwrap();
        let wrapper =
            taffy.new_with_children(Style { display: Display::Block, ..Default::default() }, &[content]).unwrap();
        let root = taffy.new_with_children(root_style(200.0), &[floated, spacer, wrapper]).unwrap();

        // The layout from before the float grew must not come back after it shrinks either
        for (float_height, x) in [(10.0, 0.0), (30.0, 50.0), (10.0, 0.0)] {
            taffy.set_style(floated, float_block(50.0, float_height, Float::Left)).unwrap();
            taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
            assert_eq!(taffy.layout(content).unwrap().location.x, x);
        }
    }

    #[test]
    fn a_block_below_the_floats_stays_cached() {
        use taffy_test_helpers::{TestNodeContext, test_measure_function};
        let mut taffy = new_test_tree();

        let first = taffy.new_leaf(block(10.0)).unwrap();
        let floated = taffy.new_leaf(float_block(50.0, 20.0, Float::Left)).unwrap();
        let auto_block = Style { display: Display::Block, ..Default::default() };
        let mut leaf = || taffy.new_leaf_with_context(auto_block.clone(), TestNodeContext::fixed(20.0, 20.0)).unwrap();
        let (beside, below) = (leaf(), leaf());
        let root = taffy.new_with_children(root_style(200.0), &[first, floated, beside, below]).unwrap();

        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        let mut count = |node| taffy.get_node_context_mut(node).unwrap().count;
        let counts = [count(beside), count(below)];

        taffy.set_style(first, block(15.0)).unwrap();
        taffy.compute_layout_with_measure(root, Size::MAX_CONTENT, test_measure_function).unwrap();
        let mut count = |node| taffy.get_node_context_mut(node).unwrap().count;
        assert_eq!([count(beside), count(below)], [counts[0] + 1, counts[1]]);
    }
}

/// Floats are placed before the margins of the blocks that follow them, which can still move the block around both
mod leading_margins {
    use super::*;

    fn block(margin_top: f32, height: Dimension) -> Style {
        let mut style = Style { display: Display::Block, ..Default::default() };
        style.margin.top = length(margin_top);
        style.size.height = height;
        style
    }

    /// The y of a float after a block that holds another float and the `children` of the block
    fn next_float_y(children: &[Style]) -> f32 {
        let mut taffy = new_test_tree();
        let mut nodes = vec![taffy.new_leaf(float_block(60.0, 70.0, Float::Left)).unwrap()];
        nodes.extend(children.iter().map(|style| taffy.new_leaf(style.clone()).unwrap()));
        let first = taffy.new_with_children(block(5.0, auto()), &nodes).unwrap();
        let next = taffy.new_leaf(float_block(150.0, 10.0, Float::Left)).unwrap();
        let root = taffy.new_with_children(root_style(200.0), &[first, next]).unwrap();
        taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
        taffy.layout(next).unwrap().location.y
    }

    #[test]
    fn floats_move_with_the_block() {
        assert_eq!(next_float_y(&[]), 75.0);
        assert_eq!(next_float_y(&[block(20.0, length(5.0))]), 90.0);
        // Margins collapse through the first one
        assert_eq!(next_float_y(&[block(20.0, auto()), block(30.0, length(5.0))]), 100.0);
        assert_eq!(next_float_y(&[block(20.0, length(5.0)), block(30.0, length(5.0))]), 90.0);
        // The margin of the second one collapses with the bottom margin of the first one
        let mut empty = block(-10.0, auto());
        empty.margin.bottom = length(25.0);
        assert_eq!(next_float_y(&[empty, block(0.0, length(5.0))]), 85.0);
    }

    #[test]
    fn floats_move_with_a_formatting_context() {
        let flow_root = Style { display: Display::FlowRoot, ..block(20.0, length(5.0)) };
        assert_eq!(next_float_y(&[flow_root.clone()]), 90.0);
        // It does not fit beside the float, so its margin does not count
        let mut wide = flow_root;
        wide.size.width = length(150.0);
        assert_eq!(next_float_y(&[wide]), 80.0);
    }
}

/// Taking floats back leaves the context as if they had not been placed
#[test]
fn restored_floats_are_like_never_placed() {
    use taffy::compute::{BlockContext, BlockFormattingContext};
    use taffy::style::FloatDirection;

    // Small pseudo-random numbers
    fn next(seed: &mut u32, limit: u32) -> u32 {
        *seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (*seed >> 16) % limit
    }
    fn place(floats: &mut BlockContext<'_>, seed: &mut u32, y: f32) -> Point<f32> {
        let size = Size { width: next(seed, 9) as f32 * 10.0, height: next(seed, 7) as f32 * 5.0 };
        let direction = if next(seed, 2) == 0 { FloatDirection::Left } else { FloatDirection::Right };
        let clear = [Clear::None, Clear::None, Clear::None, Clear::Left, Clear::Both][next(seed, 5) as usize];
        floats.place_floated_box(1, size, y, direction, clear, false)
    }

    for round in 0..500 {
        let (mut expected, mut actual) = (BlockFormattingContext::new(), BlockFormattingContext::new());
        let (mut expected, mut actual) = (expected.root_block_context(), actual.root_block_context());
        expected.set_width(100.0);
        actual.set_width(100.0);
        let mut seed = round;
        let mut y = 0.0;
        for _ in 0..12 {
            y += next(&mut seed, 4) as f32 * 4.0;
            if next(&mut seed, 3) == 0 {
                let saved = actual.save_floats();
                for _ in 0..next(&mut seed, 5) {
                    let more_y = y + next(&mut seed, 4) as f32;
                    place(&mut actual, &mut seed, more_y);
                }
                actual.restore_floats(saved);
            }
            let mut same_seed = seed;
            assert_eq!(place(&mut expected, &mut seed, y), place(&mut actual, &mut same_seed, y), "round {round}");
            let slots = [&expected, &actual].map(|floats| {
                let slot = floats.find_content_slot(y, 10.0, Clear::None, None);
                let bottoms = [Clear::Left, Clear::Right].map(|clear| floats.cleared_threshold(clear));
                (slot.x, slot.y, slot.width, slot.height, bottoms, floats.floated_content_height_contribution())
            });
            assert_eq!(slots[0], slots[1], "round {round}");
        }
    }
}
