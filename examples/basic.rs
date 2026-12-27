fn main() {
    use population_scaling::{ScaleReport, ScalingExperiment};

    let configs = &ScalingExperiment::default_configs()[..3]; // 24, 240, 2400 agents
    let report = ScaleReport::generate(configs, 10);
    println!("{}", report.to_string_report());
    assert_eq!(report.metrics.len(), 3);
}
