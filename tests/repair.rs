use population_scaling::*;

#[test]
fn four_strategies_run() {
    let report = ScaleReport::generate(&[ScaleConfig::new(400, 1600, 5, 7)], 3);
    assert_eq!(report.metrics[0].metrics.cluster_count, 5);
}

#[test]
fn win_rates_are_measured() {
    // games follow the last generation, so payoffs differ between agents
    let report = ScaleReport::generate(&[ScaleConfig::new(300, 1200, 3, 7)], 5);
    let m = &report.metrics[0].metrics;
    assert!(
        m.win_rate_mean > 0.4 && m.win_rate_mean < 0.7,
        "{}",
        m.win_rate_mean
    );
    assert!(m.win_rate_std > 0.01);
}

#[test]
fn a_later_rise_is_not_a_plateau() {
    let r = PlateauDetector::default().detect("x", &[(1, 1.0), (2, 1.0), (3, 1.0), (4, 9.0)]);
    assert!(!r.is_plateaued);
    let r = PlateauDetector::default().detect("x", &[(1, 0.0), (2, 5.0), (3, 90.0)]);
    assert!(!r.is_plateaued);
}

#[test]
fn nothing_to_fit_is_not_a_quality() {
    assert_eq!(
        ScalingLaw::new(vec![1.0], vec![2.0]).fit().quality(),
        "not known"
    );
    assert_eq!(
        ScalingLaw::new(vec![1.0, 2.0], vec![2.0, 5.0])
            .fit()
            .quality(),
        "not known"
    );
}
