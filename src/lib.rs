#[cfg(test)]
mod tests;
pub mod sequence;
pub mod scoring;
pub mod global;
pub mod local;
pub mod traceback;
pub mod result;

pub use sequence::Sequence;
pub use scoring::Scoring;
pub use global::global_alignment;
pub use local::local_alignment;
pub use result::AlignmentResult;