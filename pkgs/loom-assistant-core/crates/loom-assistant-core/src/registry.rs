use loom_assistant_protocol::ProtocolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Implemented,
    Unavailable,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    PublicSystem,
}
#[derive(Clone, Copy, Debug)]
pub struct Capability {
    pub name: &'static str,
    pub schema_version: u16,
    pub availability: Availability,
    pub maximum_output_bytes: usize,
    pub sensitivity: Sensitivity,
    pub deterministic: bool,
}
pub const REGISTRY: &[Capability] = &[
    Capability {
        name: "get_loom_identity",
        schema_version: 1,
        availability: Availability::Implemented,
        maximum_output_bytes: 8192,
        sensitivity: Sensitivity::PublicSystem,
        deterministic: false,
    },
    Capability {
        name: "get_system_summary",
        schema_version: 1,
        availability: Availability::Implemented,
        maximum_output_bytes: 8192,
        sensitivity: Sensitivity::PublicSystem,
        deterministic: false,
    },
    Capability {
        name: "get_current_generation",
        schema_version: 1,
        availability: Availability::Unavailable,
        maximum_output_bytes: 8192,
        sensitivity: Sensitivity::PublicSystem,
        deterministic: false,
    },
    Capability {
        name: "get_storage_summary",
        schema_version: 1,
        availability: Availability::Unavailable,
        maximum_output_bytes: 8192,
        sensitivity: Sensitivity::PublicSystem,
        deterministic: false,
    },
    Capability {
        name: "get_graphics_summary",
        schema_version: 1,
        availability: Availability::Unavailable,
        maximum_output_bytes: 8192,
        sensitivity: Sensitivity::PublicSystem,
        deterministic: false,
    },
];
pub fn find(name: &str) -> Result<Capability, ProtocolError> {
    REGISTRY
        .iter()
        .copied()
        .find(|capability| capability.name == name)
        .ok_or(ProtocolError::InvalidTransition)
}
