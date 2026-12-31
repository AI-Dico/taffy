//! Shared resolution logic for sizing keywords (`min-content`, `max-content`, `fit-content`,
//! `fit-content(...)`, and `stretch`) on the `width`/`height` style properties
use crate::geometry::{AbsoluteAxis, Line, Size};
use crate::style::AvailableSpace;
use crate::style::CalcHandle;
use crate::style::{BoxSizing, CoreStyle};
use crate::tree::{LayoutInput, LayoutOutput, RequestedAxis, RequestedBaselines, RunMode};
use crate::tree::{LayoutPartialTree, LayoutPartialTreeExt, NodeId, SizingMode};
use crate::util::sys::f32_max;
use crate::util::{MaybeMath, MaybeResolve, ResolveOrZero};
use crate::{CompactLength, Dimension};

/// How a sizing keyword resolves to a used size
pub(crate) enum SizingKeywordResolution {
    /// The size is the result of measuring the item under the given available space constraint
    Measure(AvailableSpace),
    /// The size resolves to an exact value without measuring the item
    Exact(f32),
}

/// Resolve an item's size style in one axis if it is a sizing keyword (`min-content`,
/// `max-content`, `fit-content`, `fit-content(...)`, or `stretch`).
///
/// - `stretch_size` is the size the item would take if stretched to fill the available space
///   (available space minus margins). Used by `fit-content` and `stretch`.
/// - `percent_resolution_basis` is the size that percentages resolve against in this axis.
///   Used by `fit-content(<percentage>)`.
///
/// Returns `None` if the size style is not a sizing keyword, or if it cannot
/// be resolved in the current context (in which case it behaves as `auto`).
#[inline]
pub(crate) fn resolve_sizing_keyword(
    style: Dimension,
    stretch_size: Option<f32>,
    percent_resolution_basis: Option<f32>,
    calc_resolver: impl Fn(CalcHandle, f32) -> f32,
) -> Option<SizingKeywordResolution> {
    #[cfg(not(feature = "calc"))]
    let _ = &calc_resolver;
    match style.tag() {
        CompactLength::MIN_CONTENT_TAG => Some(SizingKeywordResolution::Measure(AvailableSpace::MinContent)),
        CompactLength::MAX_CONTENT_TAG => Some(SizingKeywordResolution::Measure(AvailableSpace::MaxContent)),
        CompactLength::FIT_CONTENT_PX_TAG => {
            Some(SizingKeywordResolution::Measure(AvailableSpace::Definite(style.value())))
        }
        CompactLength::FIT_CONTENT_PERCENT_TAG => percent_resolution_basis
            .map(|basis| SizingKeywordResolution::Measure(AvailableSpace::Definite(basis * style.value()))),
        CompactLength::FIT_CONTENT_KEYWORD_TAG => {
            stretch_size.map(|size| SizingKeywordResolution::Measure(AvailableSpace::Definite(size)))
        }
        #[cfg(feature = "calc")]
        _ if style.is_fit_content_calc() => percent_resolution_basis.map(|basis| {
            SizingKeywordResolution::Measure(AvailableSpace::Definite(calc_resolver(style.calc_value(), basis)))
        }),
        CompactLength::STRETCH_TAG => stretch_size.map(SizingKeywordResolution::Exact),
        _ => None,
    }
}

/// The output of [`resolve_absolute_sizing_keywords`]
pub(crate) struct AbsoluteSizingKeywordsOutput {
    /// Whether the height was resolved by measuring the item's content (`min-content`,
    /// `max-content` or `fit-content`). Such a height is not definite.
    pub(crate) height_is_measured: bool,
}

/// Resolve the sizing keywords (`min-content`, `max-content`, `fit-content`, `fit-content(...)`,
/// and `stretch`) on the size styles of an absolutely positioned item, filling in the
/// corresponding `known_dimensions` axes.
///
/// - `area_size` is the size of the item's containing block (which insets and percentages
///   resolve against).
/// - `stretch_size` is the inset-modified containing block minus the item's margins. That is not the
///   whole containing block if both insets of an axis are `auto`: they come from the static position.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_absolute_sizing_keywords(
    tree: &mut impl LayoutPartialTree,
    node: NodeId,
    known_dimensions: &mut Size<Option<f32>>,
    size_style: Size<Dimension>,
    area_size: Size<f32>,
    stretch_size: Size<f32>,
    sizing_mode: SizingMode,
) -> AbsoluteSizingKeywordsOutput {
    let keyword_width = if known_dimensions.width.is_none() {
        resolve_sizing_keyword(size_style.width, Some(stretch_size.width), Some(area_size.width), |val, basis| {
            tree.calc(val, basis)
        })
    } else {
        None
    };
    let keyword_height = if known_dimensions.height.is_none() {
        resolve_sizing_keyword(size_style.height, Some(stretch_size.height), Some(area_size.height), |val, basis| {
            tree.calc(val, basis)
        })
    } else {
        None
    };

    let height_is_measured = matches!(keyword_height, Some(SizingKeywordResolution::Measure(_)));

    match (keyword_width, keyword_height) {
        // If both axes need to be measured then resolve them with a single measure call
        (
            Some(SizingKeywordResolution::Measure(available_width)),
            Some(SizingKeywordResolution::Measure(available_height)),
        ) => {
            let measured_size = tree.measure_child_size_both(
                node,
                Size::NONE,
                area_size.map(Some),
                Size { width: available_width, height: available_height },
                sizing_mode,
                Line::FALSE,
            );
            *known_dimensions = measured_size.map(Some);
        }
        (keyword_width, keyword_height) => {
            if let Some(resolution) = keyword_width {
                known_dimensions.width = Some(match resolution {
                    SizingKeywordResolution::Exact(width) => width,
                    SizingKeywordResolution::Measure(available_width) => tree.measure_child_size(
                        node,
                        *known_dimensions,
                        area_size.map(Some),
                        Size { width: available_width, height: AvailableSpace::Definite(stretch_size.height) },
                        sizing_mode,
                        AbsoluteAxis::Horizontal,
                        Line::FALSE,
                    ),
                });
            }
            if let Some(resolution) = keyword_height {
                known_dimensions.height = Some(match resolution {
                    SizingKeywordResolution::Exact(height) => height,
                    SizingKeywordResolution::Measure(available_height) => tree.measure_child_size(
                        node,
                        *known_dimensions,
                        area_size.map(Some),
                        Size {
                            width: known_dimensions
                                .width
                                .map(AvailableSpace::Definite)
                                .unwrap_or(AvailableSpace::Definite(stretch_size.width)),
                            height: available_height,
                        },
                        sizing_mode,
                        AbsoluteAxis::Vertical,
                        Line::FALSE,
                    ),
                });
            }
        }
    }

    AbsoluteSizingKeywordsOutput { height_is_measured }
}

/// Whether a limit (a `min_size` or `max_size` in one axis) is a keyword for the size of the box's content
pub(crate) fn is_content_limit(limit: Dimension) -> bool {
    limit.is_sizing_keyword() && !limit.is_stretch()
}

/// The minimum and maximum width with `fit-content(...)` as the border-box width that fits its argument, which is a
/// margin-box width. If it has a percentage of an unknown width, it is what the initial value fits.
pub(crate) fn resolve_fit_content_limits(
    (min, max): (Dimension, Dimension),
    margin: f32,
    percent_resolution_basis: Option<f32>,
    calc_resolver: impl Fn(CalcHandle, f32) -> f32,
) -> (Dimension, Dimension) {
    let resolve = |limit: Dimension, initial: Dimension| {
        if !limit.into_raw().is_fit_content() {
            return limit;
        }
        match resolve_sizing_keyword(limit, None, percent_resolution_basis, &calc_resolver) {
            Some(SizingKeywordResolution::Measure(AvailableSpace::Definite(width))) => {
                Dimension::fit_content_px(f32_max(width - margin, 0.0))
            }
            _ => initial,
        }
    };
    (resolve(min, Dimension::min_content()), resolve(max, Dimension::max_content()))
}

/// The size of a box whose minimum or maximum size is the sizing keyword `limit`, or `None` if `limit` is not
/// a keyword or behaves as the initial value. `fit-content` is the size of the content in `fit_space`. See
/// [`resolve_fit_content_limits`] for `fit-content(...)`.
#[inline]
pub(crate) fn resolve_limit(
    limit: Dimension,
    fit_space: AvailableSpace,
    stretch_size: Option<f32>,
    mut measure: impl FnMut(AvailableSpace) -> f32,
) -> Option<f32> {
    match limit.tag() {
        CompactLength::MIN_CONTENT_TAG => Some(measure(AvailableSpace::MinContent)),
        CompactLength::MAX_CONTENT_TAG => Some(measure(AvailableSpace::MaxContent)),
        CompactLength::FIT_CONTENT_KEYWORD_TAG => Some(measure(fit_space)),
        CompactLength::FIT_CONTENT_PX_TAG => Some(measure(AvailableSpace::Definite(limit.value()))),
        CompactLength::STRETCH_TAG => stretch_size,
        _ => None,
    }
}

/// The minimum or maximum size of a box, with what the aspect ratio transfers to the other axis. A limit is only
/// transferred to an axis in which the `size` of the box is automatic
/// <https://drafts.csswg.org/css-sizing-4/#aspect-ratio-size-transfers>
#[inline]
pub fn transfer_limit(
    limit: Size<Option<f32>>,
    aspect_ratio: Option<f32>,
    size: Size<Option<f32>>,
) -> Size<Option<f32>> {
    let transferred = limit.maybe_apply_aspect_ratio(aspect_ratio);
    Size {
        width: limit.width.or(transferred.width.filter(|_| size.width.is_none())),
        height: limit.height.or(transferred.height.filter(|_| size.height.is_none())),
    }
}

/// The minimum and maximum size that a box applies to itself.
///
/// In [`SizingMode::KeywordLimited`] a known dimension is limited already, and the parent limits an automatic
/// width. An automatic height is not limited, but no maximum counts if the content is the minimum. The other
/// sizing keywords do not limit it, except for `stretch`, which the parent turns into a known dimension.
///
/// In [`SizingMode::ContentSize`] the parent applies the limits to what the box returns. The flex base size is not
/// limited, and a length must not limit the content before a keyword for the size of that content does.
#[inline(always)]
pub fn own_limits(
    sizing_mode: SizingMode,
    known_dimensions: Size<Option<f32>>,
    style: &impl CoreStyle,
    min_size: Size<Option<f32>>,
    max_size: Size<Option<f32>>,
) -> (Size<Option<f32>>, Size<Option<f32>>) {
    match sizing_mode {
        SizingMode::InherentSize => (min_size, max_size),
        SizingMode::ContentSize => (Size::NONE, Size::NONE),
        SizingMode::KeywordLimited => {
            let is_unknown = known_dimensions.height.is_none();
            let has_max = is_unknown && !is_content_limit(style.min_size().height);
            (
                Size { width: None, height: min_size.height.filter(|_| is_unknown) },
                Size { width: None, height: max_size.height.filter(|_| has_max) },
            )
        }
    }
}

/// The size styles of a box with a sizing keyword in its `min_size` or `max_size`.
///
/// The box can not apply such limits itself, as they depend on its content and on the space around it. Its
/// parent uses this to turn them into known dimensions. Block containers do not do that for tables, which resolve
/// their own width.
/// Replaced elements and form controls are not supported.
#[derive(Debug, Clone, Copy)]
pub struct KeywordLimits {
    /// The `min_size` style
    min_style: Size<Dimension>,
    /// The `max_size` style
    max_style: Size<Dimension>,
    /// The border-box size, where the style has a length or a percentage
    pub(crate) size: Size<Option<f32>>,
    /// The minimum border-box size, where the style has a length or a percentage
    min_size: Size<Option<f32>>,
    /// The maximum border-box size, where the style has a length or a percentage
    max_size: Size<Option<f32>>,
    /// The sum of the padding and border
    padding_border: Size<f32>,
    /// The part of `padding_border.width` that is a fraction of the parent's width
    percentage_padding: f32,
    /// The part of `padding_border` that the size styles do not include
    box_sizing_adjustment: Size<f32>,
    /// The `aspect_ratio` style
    aspect_ratio: Option<f32>,
}

impl KeywordLimits {
    /// Whether a box has any such limits
    #[inline(always)]
    pub fn applies_to(style: &impl CoreStyle) -> bool {
        let (min, max) = (style.min_size(), style.max_size());
        [min.width, max.width, min.height, max.height].iter().any(|limit| limit.is_sizing_keyword())
            && !style.is_replaced()
            && !style.is_compressible_replaced()
    }

    /// The limits of a box in a containing block of `parent_size`, or `None` if none of them is a sizing keyword
    #[inline]
    pub fn new(
        style: &impl CoreStyle,
        parent_size: Size<Option<f32>>,
        calc: impl Fn(CalcHandle, f32) -> f32,
    ) -> Option<Self> {
        if !Self::applies_to(style) {
            return None;
        }
        let padding = style.padding().resolve_or_zero(parent_size.width, &calc);
        let border = style.border().resolve_or_zero(parent_size.width, &calc);
        let padding_border = (padding + border).sum_axes();
        let percentage_padding =
            padding.horizontal_axis_sum() - style.padding().resolve_or_zero(None, &calc).horizontal_axis_sum();
        let box_sizing_adjustment =
            if style.box_sizing() == BoxSizing::ContentBox { padding_border } else { Size::ZERO };
        let aspect_ratio = style.aspect_ratio();
        let margin = style.margin().resolve_or_zero(parent_size.width, &calc).horizontal_axis_sum();
        let (mut min_style, mut max_style) = (style.min_size(), style.max_size());
        (min_style.width, max_style.width) =
            resolve_fit_content_limits((min_style.width, max_style.width), margin, parent_size.width, &calc);
        let resolve = |size: Size<Dimension>| {
            size.maybe_resolve(parent_size, &calc)
                .maybe_apply_aspect_ratio(aspect_ratio)
                .maybe_add(box_sizing_adjustment)
        };
        Some(Self {
            min_style,
            max_style,
            // The ratio is applied to the limited size
            size: style.size().maybe_resolve(parent_size, &calc).maybe_add(box_sizing_adjustment),
            min_size: resolve(style.min_size()),
            max_size: resolve(style.max_size()),
            padding_border,
            percentage_padding,
            box_sizing_adjustment,
            aspect_ratio,
        })
    }

    /// The size where the style has a length or a percentage, within the limits that are one as well
    pub(crate) fn definite_size(&self) -> Size<Option<f32>> {
        self.size.maybe_clamp(self.min_size, self.max_size).maybe_max(self.padding_border)
    }

    /// Limit `width`, or if it is `None` the content's width in `auto_space`.
    ///
    /// `fit-content` is the content's width in `fit_space`. `stretch` is `stretch_width`: it behaves as the
    /// initial value if that is not known.
    pub(crate) fn limit_width(
        &self,
        width: Option<f32>,
        auto_space: AvailableSpace,
        fit_space: AvailableSpace,
        stretch_width: Option<f32>,
        mut measure: impl FnMut(AvailableSpace) -> f32,
    ) -> f32 {
        let mut resolve = |limit: Dimension| resolve_limit(limit, fit_space, stretch_width, &mut measure);
        // Next to a keyword, there can be a length that the aspect ratio transfers from the other axis
        let min = resolve(self.min_style.width).maybe_max(self.min_size.width).or(self.min_size.width);
        let max = resolve(self.max_style.width).maybe_min(self.max_size.width).or(self.max_size.width);
        let width = width.unwrap_or_else(|| measure(auto_space));
        f32_max(width.maybe_clamp(min, max), self.padding_border.width)
    }

    /// The minimum and maximum height, except for those that depend on the content
    fn definite_height_limits(&self, stretch_height: Option<f32>) -> (Option<f32>, Option<f32>) {
        let (min, max) = (self.min_size.height, self.max_size.height);
        (
            if self.min_style.height.is_stretch() { stretch_height.maybe_max(min).or(min) } else { min },
            if self.max_style.height.is_stretch() { stretch_height.maybe_min(max).or(max) } else { max },
        )
    }

    /// Whether the limits on `height` depend on the content
    ///
    /// In the block axis, all of the content keywords are the height that `auto` gives the box, so they need
    /// no measurement if the height is automatic. That is essential: the box is laid out with the same height
    /// afterwards, and if floats prevent that from being cached, two layouts per level take exponential time.
    fn needs_content_height(&self, height: Option<f32>, stretch_height: Option<f32>) -> bool {
        let (min, max) = (self.min_style.height, self.max_style.height);
        if height.is_some() {
            is_content_limit(min) || is_content_limit(max)
        } else {
            stretch_height.is_some() && (min.is_stretch() || max.is_stretch()) && !is_content_limit(min)
        }
    }

    /// The limited `height`, or `None` if it depends on the content (see [`Self::limit_measured_height`])
    pub(crate) fn height_without_content(&self, height: Option<f32>, stretch_height: Option<f32>) -> Option<f32> {
        if self.needs_content_height(height, stretch_height) {
            return None;
        }
        self.limit_height(height, stretch_height, || 0.0).0
    }

    /// The limited `height` of a box that is `measured_height` high with [`Self::height_without_content`]
    pub(crate) fn limit_measured_height(
        &self,
        height: Option<f32>,
        measured_height: f32,
        stretch_height: Option<f32>,
    ) -> f32 {
        if !self.needs_content_height(height, stretch_height) {
            return measured_height;
        }
        self.limit_height(height, stretch_height, || measured_height).0.unwrap_or(measured_height)
    }

    /// Limit `height`. `measure` returns the height of the content. Returns the result and whether it is definite.
    /// It is `None` if the height is automatic and the box can limit it itself (see [`own_limits`]).
    fn limit_height(
        &self,
        height: Option<f32>,
        stretch_height: Option<f32>,
        measure: impl FnOnce() -> f32,
    ) -> (Option<f32>, bool) {
        let (min, max) = (self.min_style.height, self.max_style.height);
        let (min_size, max_size) = self.definite_height_limits(stretch_height);
        if !self.needs_content_height(height, stretch_height) {
            return (height.maybe_clamp(min_size, max_size).maybe_max(self.padding_border.height), true);
        }
        let content = measure();
        let limited = height.unwrap_or(content).maybe_clamp(
            if is_content_limit(min) { Some(content) } else { min_size },
            if is_content_limit(max) { Some(content) } else { max_size },
        );
        let limited = f32_max(limited, self.padding_border.height);
        // Percentages do not resolve against a height that comes from the content
        let is_definite = height.is_some_and(|height| limited == height || limited != content);
        (if height.is_none() && limited == content { None } else { Some(limited) }, is_definite)
    }

    /// Set the known dimensions that a box is laid out or measured with to its limited size, which is computed
    /// from its `size` style where they are not known yet.
    ///
    /// `inputs` are those that the box would have without the keywords. Its available width is what an automatic
    /// width is computed from, and `fit_space` is the space that `fit-content` fits. `stretch_size` is the size
    /// with which the margin box fills the containing block. `layout` lays out the box itself.
    pub fn apply<Tree: ?Sized>(
        &self,
        tree: &mut Tree,
        inputs: &mut LayoutInput,
        fit_space: AvailableSpace,
        stretch_size: Size<Option<f32>>,
        mut layout: impl FnMut(&mut Tree, LayoutInput) -> LayoutOutput,
    ) {
        self.apply_width(tree, inputs, fit_space, stretch_size, &mut layout);
        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal {
            return;
        }
        let (height, is_definite) = self.limit_height(inputs.known_dimensions.height, stretch_size.height, || {
            let inputs = LayoutInput {
                run_mode: RunMode::ComputeSize,
                requested_baselines: RequestedBaselines::NONE,
                axis: RequestedAxis::Vertical,
                known_dimensions: Size { height: None, ..inputs.known_dimensions },
                ..*inputs
            };
            layout(tree, inputs).size.height
        });
        inputs.known_dimensions.height = height;
        inputs.known_dimensions_are_definite.height &= is_definite;
    }

    /// Like [`Self::apply`], but set the known height to the one that is still to be limited
    pub(crate) fn apply_width<Tree: ?Sized>(
        &self,
        tree: &mut Tree,
        inputs: &mut LayoutInput,
        fit_space: AvailableSpace,
        stretch_size: Size<Option<f32>>,
        mut layout: impl FnMut(&mut Tree, LayoutInput) -> LayoutOutput,
    ) {
        inputs.sizing_mode = SizingMode::KeywordLimited;
        let mut known_dimensions = inputs.known_dimensions.or(self.size);
        let measure =
            LayoutInput { run_mode: RunMode::ComputeSize, requested_baselines: RequestedBaselines::NONE, ..*inputs };
        let adjustment = self.box_sizing_adjustment;
        if let (Some(ratio), Size { width: None, height: Some(height) }) = (self.aspect_ratio, self.size) {
            let (min, max) = self.definite_height_limits(stretch_size.height);
            let height = f32_max(height.maybe_clamp(min, max), self.padding_border.height);
            known_dimensions.width = Some((height - adjustment.height) * ratio + adjustment.width);
        }

        let auto_space = inputs.available_space.width;
        let width =
            self.limit_width(known_dimensions.width, auto_space, fit_space, stretch_size.width, |available_width| {
                // Nested boxes would take exponential time if they were measured in more ways than their caches
                // hold, so the width of the parent is left out. Only the padding depends on it.
                let available_width = available_width.maybe_sub(self.percentage_padding);
                let inputs = LayoutInput {
                    axis: RequestedAxis::Horizontal,
                    known_dimensions: Size { width: None, height: known_dimensions.height },
                    parent_size: Size { width: None, ..inputs.parent_size },
                    available_space: Size { width: available_width, ..inputs.available_space },
                    ..measure
                };
                layout(tree, inputs).size.width + self.percentage_padding
            });
        inputs.known_dimensions.width = Some(width);

        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal {
            return;
        }
        if let (Some(ratio), Size { width: Some(_), height: None }, None) =
            (self.aspect_ratio, self.size, known_dimensions.height)
        {
            known_dimensions.height = Some((width - adjustment.width) / ratio + adjustment.height);
        }
        inputs.known_dimensions.height = known_dimensions.height;
    }
}
