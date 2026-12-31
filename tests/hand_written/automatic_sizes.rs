//! Automatic sizes that come from an aspect ratio, a percentage gap or the content of a table. The numbers are those
//! of Chrome.

use taffy::prelude::*;
use taffy_test_helpers::new_test_tree;

/// The sizes of a container in a block of the given width, and of its only child
fn sizes(container: Style, child: Style, width: f32) -> (Size<f32>, Size<f32>) {
    let mut taffy = new_test_tree();
    let child = taffy.new_leaf(child).unwrap();
    let container = taffy.new_with_children(container, &[child]).unwrap();
    let block = Style { size: Size { width: length(width), height: auto() }, ..block() };
    let root = taffy.new_with_children(block, &[container]).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
    (taffy.layout(container).unwrap().size, taffy.layout(child).unwrap().size)
}

fn block() -> Style {
    Style { display: Display::Block, ..Default::default() }
}

fn sized(width: f32, height: f32) -> Style {
    Style { size: Size { width: length(width), height: length(height) }, ..block() }
}

const fn size(width: f32, height: f32) -> Size<f32> {
    Size { width, height }
}

#[test]
fn ratio_gives_a_container_its_height() {
    for display in [Display::Flex, Display::Grid, Display::Block] {
        let container = Style { display, aspect_ratio: Some(4.0), ..Default::default() };
        assert_eq!(sizes(container.clone(), sized(10.0, 10.0), 200.0).0, size(200.0, 50.0), "{display:?}");
        // The content is a minimum unless there is another one
        assert_eq!(sizes(container.clone(), sized(10.0, 80.0), 200.0).0, size(200.0, 80.0), "{display:?}");
        let min_size = Size { width: auto(), height: length(0.0) };
        let shrinking = Style { min_size, ..container.clone() };
        assert_eq!(sizes(shrinking, sized(10.0, 80.0), 200.0).0, size(200.0, 50.0), "{display:?}");
        // The ratio applies to the content box, and to the width after its limits
        let padding = Rect::length(10.0);
        let padded = Style { padding, box_sizing: taffy::BoxSizing::ContentBox, ..container.clone() };
        assert_eq!(sizes(padded, sized(10.0, 10.0), 200.0).0, size(200.0, 65.0), "{display:?}");
        let max_size = Size { width: length(100.0), height: auto() };
        let limited = Style { max_size, size: Size { width: length(200.0), height: auto() }, ..container };
        assert_eq!(sizes(limited, sized(10.0, 10.0), 200.0).0, size(100.0, 25.0), "{display:?}");
    }
}

#[test]
fn limits_are_not_transferred_to_an_axis_with_a_size() {
    let item = Style { aspect_ratio: Some(2.0), flex_shrink: 0.0, ..block() };
    let items = [
        (Style { max_size: Size { width: length(50.0), height: auto() }, ..item.clone() }, size(40.0, 40.0)),
        (Style { min_size: Size { width: length(30.0), height: auto() }, ..item.clone() }, size(40.0, 10.0)),
        (Style { max_size: Size { width: auto(), height: length(30.0) }, ..item.clone() }, size(100.0, 20.0)),
        (Style { min_size: Size { width: auto(), height: length(30.0) }, ..item }, size(20.0, 40.0)),
    ];
    for (item, wanted) in items {
        let item = Style { size: wanted.map(length), ..item };
        for display in [Display::Flex, Display::Grid, Display::Block] {
            let container = Style { display, align_items: AlignItems::START, ..Default::default() };
            assert_eq!(sizes(container, item.clone(), 200.0).1, wanted, "{display:?} {item:?}");
        }
        let mut taffy = new_test_tree();
        let root = taffy.new_leaf(item).unwrap();
        taffy.compute_layout(root, Size { width: length(300.0), height: length(300.0) }).unwrap();
        assert_eq!(taffy.layout(root).unwrap().size, wanted);
    }
}

#[test]
fn ratio_gives_a_column_item_its_height_from_its_fit_content_width() {
    let column = Style { flex_direction: FlexDirection::Column, align_items: AlignItems::CENTER, ..Default::default() };
    let min_size = Size { width: auto(), height: length(50.0) };
    let item = Style { aspect_ratio: Some(2.0), min_size, ..block() };
    assert_eq!(sizes(column, item, 200.0), (size(200.0, 50.0), size(100.0, 50.0)));
}

#[test]
fn percentage_gap_of_an_automatic_height_is_zero() {
    let mut taffy = new_test_tree();
    let items = [0, 1].map(|_| taffy.new_leaf(sized(20.0, 20.0)).unwrap());
    let style = Style {
        flex_direction: FlexDirection::Column,
        gap: Size { width: length(0.0), height: percent(0.5) },
        ..Default::default()
    };
    let root = taffy.new_with_children(style.clone(), &items).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(taffy.layout(root).unwrap().size.height, 40.0);
    assert_eq!(taffy.layout(items[1]).unwrap().location.y, 20.0);

    let size = Size { width: auto(), height: length(100.0) };
    taffy.set_style(root, Style { size, ..style }).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(taffy.layout(items[1]).unwrap().location.y, 70.0);
}

#[test]
fn table_items_do_not_shrink_below_their_content() {
    let mut taffy = new_test_tree();
    let content = taffy.new_leaf(sized(100.0, 20.0)).unwrap();
    let min_size = Size { width: length(0.0), height: auto() };
    let item = Style { min_size, ..block() };
    let table = taffy.new_with_children(Style { item_is_table: true, ..item.clone() }, &[content]).unwrap();
    let container = Style { size: Size { width: length(50.0), height: auto() }, ..Default::default() };
    let root = taffy.new_with_children(container, &[table]).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(taffy.layout(table).unwrap().size.width, 100.0);

    taffy.set_style(table, item).unwrap();
    taffy.compute_layout(root, Size::MAX_CONTENT).unwrap();
    assert_eq!(taffy.layout(table).unwrap().size.width, 50.0);
}
