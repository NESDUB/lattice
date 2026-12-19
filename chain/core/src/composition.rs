//! Read-only graph component composition. The same atomic geometry and
//! semantic facts drive visual parts; no Lattice state transitions live here.
//! Numeric tuning comes from the design spec, supplied by an adapter.

use crate::{
    anchor::Anchor,
    geometry::{Bounds, Point, Vector},
    intent::{ActionIntent, GraphId},
    path::{Path, PathSample},
    primitive::{Primitive, PrimitiveError},
    semantic::{Attention, CapabilityState, ColorRole, Status},
    transform::Transform,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositionError {
    EmptyLabel,
    InvalidTuning,
    InvalidProgress,
    PlannedCoverage,
    InvalidGeometry,
    TooFewOptions,
    DuplicateOption,
    UnknownOption,
}
impl From<PrimitiveError> for CompositionError {
    fn from(_: PrimitiveError) -> Self {
        Self::InvalidGeometry
    }
}
type Result<T> = std::result::Result<T, CompositionError>;

// Attach a local point to a target with a positive uniform scale and clockwise
// rotation. This is a geometry operation only: no parent/dependency inference.
pub fn attach(local: Point, target: Point, rotation: f64, scale: f64) -> Result<Transform> {
    if !local.is_finite()
        || !target.is_finite()
        || !rotation.is_finite()
        || !scale.is_finite()
        || scale <= 0.
    {
        return Err(CompositionError::InvalidTuning);
    }
    let map = Transform::translation(Vector::new(-local.x, -local.y))
        .then(Transform::scale(scale, scale))
        .then(Transform::rotation(rotation))
        .then(Transform::translation(Vector::new(target.x, target.y)));
    if !map.is_finite() || !map.point(local).is_finite() {
        return Err(CompositionError::InvalidGeometry);
    }
    Ok(map)
}

fn label(value: impl Into<String>) -> Result<String> {
    let value = value.into();
    if value.trim().is_empty() {
        return Err(CompositionError::EmptyLabel);
    }
    Ok(value)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationMeasures {
    pub ring_radius: f64,
    pub ring_stroke: f64,
    pub active_dot_radius: f64,
    pub pulse_inner_radius: f64,
    pub pulse_outer_radius: f64,
    pub pulse_stroke: f64,
    pub outer_opacity: f64,
    pub focus_scale: f64,
    /// Screen-facing label attachment relative to the marker center.
    pub label_offset: Vector,
}
impl StationMeasures {
    pub fn validate(self) -> Result<Self> {
        let positive = [
            self.ring_radius,
            self.ring_stroke,
            self.active_dot_radius,
            self.pulse_inner_radius,
            self.pulse_outer_radius,
            self.pulse_stroke,
            self.focus_scale,
        ];
        if !positive.iter().all(|v| v.is_finite() && *v > 0.)
            || !self.outer_opacity.is_finite()
            || !(0. ..=1.).contains(&self.outer_opacity)
            || !self.label_offset.is_finite()
            || self.focus_scale <= 1.
            || self.active_dot_radius >= self.ring_radius - self.ring_stroke / 2.
            || self.pulse_inner_radius - self.pulse_stroke / 2.
                <= self.ring_radius + self.ring_stroke / 2.
            || self.pulse_outer_radius - self.pulse_stroke / 2.
                <= self.pulse_inner_radius + self.pulse_stroke / 2.
            || (self.pulse_inner_radius - self.pulse_stroke / 2.) * self.focus_scale
                <= self.pulse_outer_radius + self.pulse_stroke / 2.
            || !(self.pulse_outer_radius * self.focus_scale).is_finite()
            || !(self.pulse_stroke * self.focus_scale).is_finite()
        {
            return Err(CompositionError::InvalidTuning);
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StationPartKind {
    Marker,
    ActiveDot,
    AttentionOuter,
    AttentionInner,
    FocusOuter,
    FocusInner,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub role: ColorRole,
    pub width: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct StationPart {
    pub kind: StationPartKind,
    pub primitive: Primitive,
    pub fill: Option<ColorRole>,
    pub stroke: Option<Stroke>,
    pub opacity: f64,
}
#[derive(Debug, Clone, PartialEq)]
pub struct StationVisual {
    /// Parts appear from back to front. Actual marker center is the local origin.
    pub parts: Vec<StationPart>,
    pub center_anchor: Anchor,
    pub label_anchor: Anchor,
    pub primary_attention: Option<Attention>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    id: GraphId,
    label: String,
    owner: Option<String>,
    status: Status,
}
impl Station {
    pub fn new(
        id: GraphId,
        title: impl Into<String>,
        owner: Option<String>,
        status: Status,
    ) -> Result<Self> {
        Ok(Self {
            id,
            label: label(title)?,
            owner: owner.map(label).transpose()?,
            status,
        })
    }
    pub fn id(&self) -> &GraphId {
        &self.id
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }
    pub fn status(&self) -> Status {
        self.status
    }
    pub fn inspect(&self) -> ActionIntent {
        ActionIntent::InspectCapability {
            capability: self.id.clone(),
        }
    }
    /// No state flags are discarded. The primary overlay merely selects what
    /// to draw when multiple attention flags are present. Pause is text metadata.
    pub fn visual(&self, measures: StationMeasures) -> Result<StationVisual> {
        let m = measures.validate()?;
        let primary = self.status.primary_attention();
        let role = self.status.state.color_role();
        let center = Point::ORIGIN;
        let mut parts = vec![StationPart {
            kind: StationPartKind::Marker,
            primitive: Primitive::circle(center, m.ring_radius)?,
            fill: Some(if self.status.state == CapabilityState::Settled {
                role
            } else {
                ColorRole::Canvas
            }),
            stroke: Some(Stroke {
                role,
                width: m.ring_stroke,
            }),
            opacity: 1.,
        }];
        if self.status.state == CapabilityState::Active {
            parts.push(StationPart {
                kind: StationPartKind::ActiveDot,
                primitive: Primitive::circle(center, m.active_dot_radius)?,
                fill: Some(role),
                stroke: None,
                opacity: 1.,
            });
        }
        let mut envelope = |outer, inner, role, scale: f64| -> Result<()> {
            for (kind, r, opacity) in [
                (outer, m.pulse_outer_radius, m.outer_opacity),
                (inner, m.pulse_inner_radius, 1.),
            ] {
                parts.push(StationPart {
                    kind,
                    primitive: Primitive::circle(center, r * scale)?,
                    fill: None,
                    stroke: Some(Stroke {
                        role,
                        width: m.pulse_stroke * scale,
                    }),
                    opacity,
                });
            }
            Ok(())
        };
        if let Some(attention) = primary {
            envelope(
                StationPartKind::AttentionOuter,
                StationPartKind::AttentionInner,
                attention.color_role(),
                1.,
            )?;
        }
        if self.status.focused {
            envelope(
                StationPartKind::FocusOuter,
                StationPartKind::FocusInner,
                ColorRole::Focus,
                m.focus_scale,
            )?;
        }
        Ok(StationVisual {
            parts,
            center_anchor: Anchor::new("center", center, None)
                .map_err(|_| CompositionError::InvalidGeometry)?,
            label_anchor: Anchor::new("label", center + m.label_offset, None)
                .map_err(|_| CompositionError::InvalidGeometry)?,
            primary_attention: primary,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coverage(f64);
impl Coverage {
    pub fn new(fraction: f64) -> Result<Self> {
        if !fraction.is_finite() || !(0. ..=1.).contains(&fraction) {
            return Err(CompositionError::InvalidProgress);
        }
        Ok(Self(fraction))
    }
    pub fn fraction(self) -> f64 {
        self.0
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Continuity {
    Solid,
    Planned,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RouteSection {
    path: Path,
    continuity: Continuity,
    coverage: Option<Coverage>,
}
impl RouteSection {
    pub fn new(path: Path, continuity: Continuity, coverage: Option<Coverage>) -> Result<Self> {
        if continuity == Continuity::Planned && coverage.is_some() {
            return Err(CompositionError::PlannedCoverage);
        }
        Ok(Self {
            path,
            continuity,
            coverage,
        })
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn continuity(&self) -> Continuity {
        self.continuity
    }
    pub fn coverage(&self) -> Option<Coverage> {
        self.coverage
    }
    pub fn track_role(&self) -> ColorRole {
        ColorRole::Route
    }
    pub fn coverage_role(&self) -> Option<ColorRole> {
        self.coverage.map(|_| ColorRole::Active)
    }
    pub fn coverage_length(&self) -> Option<f64> {
        self.coverage.map(|c| c.fraction() * self.path.length())
    }
    pub fn coverage_end(&self) -> Option<PathSample> {
        self.coverage
            .and_then(|c| self.path.sample_fraction(c.fraction()))
    }
    pub fn anchors(&self) -> Result<[Anchor; 2]> {
        let make = |id, fraction| -> Result<Anchor> {
            let s = self
                .path
                .sample_fraction(fraction)
                .ok_or(CompositionError::InvalidGeometry)?;
            Anchor::new(id, s.point, Some(s.tangent)).map_err(|_| CompositionError::InvalidGeometry)
        };
        Ok([make("in", 0.)?, make("out", 1.)?])
    }
}

/// Recommendations and selected treatments describe choice UI, not capability state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionTreatment {
    Neutral,
    Recommended,
    Selected,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionRoles {
    pub fill: ColorRole,
    pub stroke: ColorRole,
    pub text: ColorRole,
}
impl ActionTreatment {
    pub const fn roles(self) -> ActionRoles {
        match self {
            Self::Neutral => ActionRoles {
                fill: ColorRole::Canvas,
                stroke: ColorRole::Route,
                text: ColorRole::Text,
            },
            Self::Recommended => ActionRoles {
                fill: ColorRole::Canvas,
                stroke: ColorRole::Decision,
                text: ColorRole::Decision,
            },
            Self::Selected => ActionRoles {
                fill: ColorRole::Decision,
                stroke: ColorRole::Decision,
                text: ColorRole::Canvas,
            },
        }
    }
    /// Label width is measured by the renderer/font adapter. The native shape
    /// uses true capsule geometry: height/2 radius, not a stretched ring.
    pub fn capsule(self, label_width: f64, height: f64, padding_x: f64) -> Result<Primitive> {
        if ![label_width, height, padding_x]
            .iter()
            .all(|v| v.is_finite())
            || label_width <= 0.
            || height <= 0.
            || padding_x < 0.
        {
            return Err(CompositionError::InvalidTuning);
        }
        let width = (label_width + 2. * padding_x).max(height);
        let bounds =
            Bounds::from_xywh(0., 0., width, height).ok_or(CompositionError::InvalidGeometry)?;
        Ok(Primitive::rounded_rect(bounds, height / 2.)?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchGate {
    id: GraphId,
    expanded: bool,
    child_count: u32,
}
impl BranchGate {
    pub fn new(id: GraphId, expanded: bool, child_count: u32) -> Self {
        Self {
            id,
            expanded,
            child_count,
        }
    }
    pub fn expanded(&self) -> bool {
        self.expanded
    }
    pub fn child_count(&self) -> u32 {
        self.child_count
    }
    pub fn hidden_count(&self) -> u32 {
        if self.expanded {
            0
        } else {
            self.child_count
        }
    }
    /// Produce an explicit target state, not a blind toggle command. The host
    /// still checks that the branch ID and observed state remain current.
    pub fn request_toggle(&self) -> Option<ActionIntent> {
        if self.child_count == 0 {
            return None;
        }
        Some(ActionIntent::SetBranchExpanded {
            branch: self.id.clone(),
            expanded: !self.expanded,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionOption {
    id: GraphId,
    label: String,
}
impl DecisionOption {
    pub fn new(id: GraphId, title: impl Into<String>) -> Result<Self> {
        Ok(Self {
            id,
            label: label(title)?,
        })
    }
    pub fn id(&self) -> &GraphId {
        &self.id
    }
    pub fn label(&self) -> &str {
        &self.label
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionSwitch {
    id: GraphId,
    question: String,
    options: Vec<DecisionOption>,
    recommended: Option<GraphId>,
    selected: Option<GraphId>,
}
impl DecisionSwitch {
    pub fn new(
        id: GraphId,
        question: impl Into<String>,
        options: Vec<DecisionOption>,
        recommended: Option<GraphId>,
        selected: Option<GraphId>,
    ) -> Result<Self> {
        if options.len() < 2 {
            return Err(CompositionError::TooFewOptions);
        }
        let mut known = BTreeSet::new();
        for option in &options {
            if !known.insert(&option.id) {
                return Err(CompositionError::DuplicateOption);
            }
        }
        if [&recommended, &selected]
            .iter()
            .any(|x| x.as_ref().is_some_and(|id| !known.contains(id)))
        {
            return Err(CompositionError::UnknownOption);
        }
        Ok(Self {
            id,
            question: label(question)?,
            options,
            recommended,
            selected,
        })
    }
    pub fn question(&self) -> &str {
        &self.question
    }
    pub fn options(&self) -> &[DecisionOption] {
        &self.options
    }
    pub fn selected(&self) -> Option<&GraphId> {
        self.selected.as_ref()
    }
    pub fn recommended(&self) -> Option<&GraphId> {
        self.recommended.as_ref()
    }
    pub fn treatment(&self, option: &GraphId) -> Result<ActionTreatment> {
        if !self.options.iter().any(|o| o.id() == option) {
            return Err(CompositionError::UnknownOption);
        }
        Ok(if self.selected.as_ref() == Some(option) {
            ActionTreatment::Selected
        } else if self.recommended.as_ref() == Some(option) {
            ActionTreatment::Recommended
        } else {
            ActionTreatment::Neutral
        })
    }
    /// Re-selecting the already selected option is a no-op. Choosing another
    /// emits a request only; it does not change this immutable snapshot.
    pub fn request_select(&self, option: &GraphId) -> Result<Option<ActionIntent>> {
        self.treatment(option)?;
        Ok(if self.selected.as_ref() == Some(option) {
            None
        } else {
            Some(ActionIntent::SelectDecisionOption {
                decision: self.id.clone(),
                option: option.clone(),
            })
        })
    }
    pub fn request_clear(&self) -> Option<ActionIntent> {
        self.selected
            .as_ref()
            .map(|_| ActionIntent::ClearDecisionSelection {
                decision: self.id.clone(),
            })
    }
}
