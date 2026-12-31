//! Automatic sizes that come from a preferred aspect ratio
use crate::geometry::Size;
use crate::style::{BoxSizing, CoreStyle};
use crate::tree::{LayoutInput, LayoutOutput, RequestedAxis, RequestedBaselines, RunMode, SizingMode};
use crate::util::MaybeMath;
use crate::util::sys::f32_max;

/// The maximum size of a box, with the width that its maximum height gives it if its width is automatic. The maximum
/// width is not transferred to the height, as the height follows from the limited width and is larger if the content is.
#[inline]
pub(crate) fn transfer_maximum(
    max_size: Size<Option<f32>>,
    aspect_ratio: Option<f32>,
    width_is_auto: bool,
) -> Size<Option<f32>> {
    let aspect_ratio = aspect_ratio.filter(|_| width_is_auto);
    Size { width: max_size.maybe_apply_aspect_ratio(aspect_ratio).width, height: max_size.height }
}

/// The preferred aspect ratio of a flex or grid container that has to be applied to its automatic size
pub(crate) struct ContainerRatio {
    /// The `aspect_ratio` style
    ratio: f32,
    /// The part of the border box that the ratio does not apply to
    inset: Size<f32>,
    /// Whether the automatic minimum size keeps the container as high as its content
    /// <https://drafts.csswg.org/css-sizing-4/#aspect-ratio-minimum>
    has_content_floor: bool,
}

impl ContainerRatio {
    /// The ratio of a container, or `None` if it has none or if its parent has applied it already (see
    /// [`SizingMode::ContentSize`]). `padding_border` is the sum of its padding and border.
    #[inline]
    pub(crate) fn new(style: &impl CoreStyle, sizing_mode: SizingMode, padding_border: Size<f32>) -> Option<Self> {
        if sizing_mode == SizingMode::ContentSize {
            return None;
        }
        let overflow = style.overflow();
        let is_scroll_container = overflow.x.is_scroll_container() || overflow.y.is_scroll_container();
        Some(Self {
            ratio: style.aspect_ratio()?,
            inset: if style.box_sizing() == BoxSizing::ContentBox { padding_border } else { Size::ZERO },
            has_content_floor: style.min_size().height.is_auto() && !is_scroll_container,
        })
    }

    /// Transfer the size in one axis to the other one
    fn transfer(&self, size: Size<Option<f32>>) -> Size<Option<f32>> {
        size.maybe_sub(self.inset).maybe_apply_aspect_ratio(Some(self.ratio)).maybe_add(self.inset)
    }

    /// Set the known dimensions that are automatic. `layout` lays out the container without its ratio.
    pub(crate) fn apply<Tree: ?Sized>(
        &self,
        tree: &mut Tree,
        inputs: &mut LayoutInput,
        min_size: Size<Option<f32>>,
        max_size: Size<Option<f32>>,
        mut layout: impl FnMut(&mut Tree, LayoutInput) -> LayoutOutput,
    ) {
        let measure =
            LayoutInput { run_mode: RunMode::ComputeSize, requested_baselines: RequestedBaselines::NONE, ..*inputs };
        let known = &mut inputs.known_dimensions;
        let width = known.width.or(self.transfer(*known).width.maybe_clamp(min_size.width, max_size.width));
        let width = width
            .unwrap_or_else(|| layout(tree, LayoutInput { axis: RequestedAxis::Horizontal, ..measure }).size.width);
        known.width = Some(width);
        if known.height.is_some()
            || (inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal)
        {
            return;
        }

        let ratio_height = self.transfer(*known).height.maybe_clamp(min_size.height, max_size.height).unwrap_or(0.0);
        let content_height = if self.has_content_floor {
            let known_dimensions = Size { width: Some(width), height: None };
            layout(tree, LayoutInput { axis: RequestedAxis::Vertical, known_dimensions, ..measure }).size.height
        } else {
            0.0
        };
        known.height = Some(f32_max(ratio_height, content_height));
        inputs.known_dimensions_are_definite.height = ratio_height >= content_height;
    }
}
