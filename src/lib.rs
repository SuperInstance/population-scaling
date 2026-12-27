#![allow(
    clippy::should_implement_trait,
    clippy::vec_init_then_push,
    clippy::needless_range_loop
)]

mod divergence;
mod law;
mod metrics;
mod plateau;
mod report;
mod scaling;

pub use divergence::js_divergence;
pub use divergence::CrossScaleComparison;
pub use law::{PowerLawFit, ScalingLaw};
pub use metrics::{DistributionMetrics, MetricsAtScale};
pub use plateau::{PlateauDetector, PlateauResult};
pub use report::ScaleReport;
pub use scaling::{
    Agent, Population, Rng, ScaleConfig, ScalingExperiment, MAX_AGENTS, MAX_GAMES, MAX_STRATEGIES,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
