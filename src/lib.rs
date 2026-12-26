mod divergence;
mod law;
mod metrics;
mod plateau;
mod report;
mod scaling;

pub use divergence::CrossScaleComparison;
pub use law::{PowerLawFit, ScalingLaw};
pub use metrics::{DistributionMetrics, MetricsAtScale};
pub use plateau::{PlateauDetector, PlateauResult};
pub use report::ScaleReport;
pub use scaling::{ScaleConfig, ScalingExperiment};
