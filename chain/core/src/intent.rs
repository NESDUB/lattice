//! Graph-local requests. No command execution, persistence, automation, or state
//! transitions are performed here. The host must resolve, authorize and accept
//! any request against current project facts.

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GraphId(String);
impl GraphId {
    pub fn new(value: impl Into<String>) -> Option<Self> {
        let value = value.into();
        if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
            return None;
        }
        Some(Self(value))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// IDs are stable model identities, never labels, component names or positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionIntent {
    InspectCapability { capability: GraphId },
    SetBranchExpanded { branch: GraphId, expanded: bool },
    SelectDecisionOption { decision: GraphId, option: GraphId },
    ClearDecisionSelection { decision: GraphId },
}
