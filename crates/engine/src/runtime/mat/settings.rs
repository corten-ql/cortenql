//! The settings of materialization.
/// Whether selective resolvers can be run again when more of their fields are needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct MatSettings {
    /// Turns materialization on. Off by default, and then every resolver runs once, as if it were not selective.
    pub is_enabled: bool,
}
