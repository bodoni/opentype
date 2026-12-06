//! The [common layout tables][1].
//!
//! [1]: https://learn.microsoft.com/en-us/typography/opentype/spec/chapter2

pub mod class;
pub mod context;
pub mod correction;
pub mod coverage;
pub mod directory;
pub mod feature;
pub mod language;
pub mod lookup;
pub mod script;

pub(crate) mod mapping;

pub use class::Record as Class;
pub use context::{ChainedRecord as ChainedContext, Record as Context};
pub use correction::Record as Correction;
pub use coverage::Record as Coverage;
pub use directory::Table as Directory;
pub use feature::{Records as Features, Tag as Feature};
pub use language::Tag as Language;
pub use lookup::Records as Lookups;
pub use script::{Records as Scripts, Tag as Script};
