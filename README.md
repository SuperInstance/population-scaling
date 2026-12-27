# Population Scaling

**Population scaling** studies how the strategy mix of a simulated population of game-playing agents changes as the number of agents grows. Agents hold one of `k` cyclic strategies (rock-paper-scissors for `k = 3`), play random pairs, and the better half is copied each generation. A "cluster" here means a strategy held by more than 5% of agents, so there are never more than `k` of them (and never more than 20).

## Why It Matters

A key question in multi-agent systems: do the macroscopic properties of a population remain stable as it scales? If they settle at large N, results from small simulations may transfer to larger ones. This crate runs the same experiment at several sizes and compares the results. It answers only for the simple game simulated here.

## How It Works

For each `ScaleConfig` (population size, games per generation, number of strategies, seed) the experiment runs the generations and then one more round of games, and measures:

- **cluster count**: strategies above a 5% share
- **win rate** mean and standard deviation: payoff per game of each agent that played
- **entropy** of the strategy mix, also normalized by its maximum

Across sizes it then computes:

- **Power-law fit** `y = a · N^b` by least squares on the logarithms. With fewer than three points, or a constant `y`, R² and the quality are "not known".
- **Plateau**: the first size of a run of small relative changes that lasts to the largest size (default: below 5% for at least 2 steps).
- **Jensen-Shannon divergence** between the strategy mixes of consecutive sizes. A smaller divergence in later steps is a trend in these runs, not a proof of convergence.

Supported: up to 1,000,000 agents, 10,000,000 games per generation, 10,000 generations and 256 strategies. A config outside the size or strategy limits gives an empty population.

## Quick Start

```rust
use population_scaling::{ScaleReport, ScalingExperiment};

let configs = &ScalingExperiment::default_configs()[..3]; // 24, 240, 2400 agents
let report = ScaleReport::generate(configs, 10);
println!("{}", report.to_string_report());
assert_eq!(report.metrics.len(), 3);
```

```bash
cargo build
cargo test
```

## API

| Type | Description |
|------|-------------|
| `ScaleConfig` | Population size, games per generation, strategies, seed |
| `ScalingExperiment` | Runs the configs |
| `Population`, `Agent`, `Rng` | The simulation itself |
| `MetricsAtScale`, `DistributionMetrics` | Measurements at one size |
| `ScalingLaw`, `PowerLawFit` | Power-law fit `y = a · N^b` |
| `PlateauDetector`, `PlateauResult` | Trailing flat run detector |
| `CrossScaleComparison`, `js_divergence` | Jensen-Shannon divergence between sizes |
| `ScaleReport` | All of the above |

## Architecture Notes

Population Scaling is meant to probe the SuperInstance idea that γ + η = C holds at any scale. The simulation here has no γ or η quantities, so it does not test that. Earlier notes reported 7, 10 and 14 clusters and a cluster-count power law; with 3 strategies these cannot occur. See [ARCHITECTURE.md](https://github.com/SuperInstance/SuperInstance/blob/main/ARCHITECTURE.md).

## References

1. Newman, M. E. J. (2005). "Power laws, Pareto distributions and Zipf's law." *Contemporary Physics*, 46(5), 323–351.
2. Vicsek, T. (2001). "Complexity: The Bigger Picture." *Nature*, 411, 421.
3. Wolfram, S. (2002). *A New Kind of Science*. Wolfram Media. — On scaling in cellular automata and rule-based systems.

## Installation

```toml
[dependencies]
population-scaling = "0.2"
```

## Links

- API docs: https://docs.rs/population-scaling
- crates.io: https://crates.io/crates/population-scaling

## License

MIT
