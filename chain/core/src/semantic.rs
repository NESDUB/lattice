//! Presentation of existing Lattice facts. No project state transitions live here.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityState {
    Uncommitted,
    Active,
    Settled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attention {
    Decision,
    Blocked,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorRole {
    Canvas,
    Text,
    Route,
    Uncommitted,
    Active,
    Settled,
    Decision,
    Blocked,
    Review,
    Focus,
}

impl CapabilityState {
    pub const fn color_role(self) -> ColorRole {
        match self {
            Self::Uncommitted => ColorRole::Uncommitted,
            Self::Active => ColorRole::Active,
            Self::Settled => ColorRole::Settled,
        }
    }
}
impl Attention {
    pub const fn color_role(self) -> ColorRole {
        match self {
            Self::Decision => ColorRole::Decision,
            Self::Blocked => ColorRole::Blocked,
            Self::Review => ColorRole::Review,
        }
    }
}

/// The proposed cross-project semantic palette, shared by both adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba8(pub u8, pub u8, pub u8, pub u8);

impl ColorRole {
    pub const fn rgba(self) -> Rgba8 {
        let (r, g, b) = match self {
            Self::Canvas => (0x26, 0x26, 0x29),
            Self::Text => (0xf1, 0xf2, 0xf4),
            Self::Route => (0x90, 0x95, 0x9e),
            Self::Uncommitted => (0xb7, 0xbb, 0xc5),
            Self::Active => (0x79, 0xb9, 0xff),
            Self::Settled => (0x6d, 0xd9, 0xa4),
            Self::Decision => (0xff, 0xd0, 0x74),
            Self::Blocked => (0xff, 0x8b, 0x89),
            Self::Review => (0xc9, 0xac, 0xff),
            Self::Focus => (0xff, 0xff, 0xff),
        };
        Rgba8(r, g, b, 255)
    }
}

/// Attention, focus and suspension are independent of the stored capability state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Status {
    pub state: CapabilityState,
    pub decision: bool,
    pub blocked: bool,
    pub review: bool,
    pub focused: bool,
    pub paused: bool,
}

impl Status {
    pub fn primary_attention(self) -> Option<Attention> {
        if self.blocked {
            Some(Attention::Blocked)
        } else if self.decision {
            Some(Attention::Decision)
        } else if self.review {
            Some(Attention::Review)
        } else {
            None
        }
    }
}
