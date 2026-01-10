use rand::rng;
use rand_distr::Distribution;
use rand_distr::Poisson;
use plotters::prelude::*;


struct SimulationParameters {
    time_steps: usize,
    buy_order_probability: f64
}

struct Parameters {
    a: f64,
    b: f64,
    c: f64,
}


const SIMULATION_PARAMETERS: SimulationParameters  = SimulationParameters{
    time_steps: 10_000_000,
    buy_order_probability: 0.5
};

const PARAMETERS: Parameters = Parameters {
    a: 0.5,
    b: 0.5,
    c: 10.
};




fn main() {
    let order_num_distribution = Poisson::new(PARAMETERS.c).unwrap();
    let mut rng = rng();

    let mut spreads = Vec::new(); 

    for _ in 0..SIMULATION_PARAMETERS.time_steps {

        let num_orders = order_num_distribution.sample(&mut rng).round() as usize;
        let mut num_buy_orders: usize = 0;
        let mut num_sell_orders: usize = 0;
        for _ in 0..num_orders {
            if rand::random_bool(SIMULATION_PARAMETERS.buy_order_probability) {
                num_buy_orders += 1;
            } else {
                num_sell_orders += 1;
            }
        }
        if num_buy_orders == 0 || num_sell_orders == 0 {
            continue;
        }

        let mut buy_orders: Vec<f64> = Vec::new();
        for _ in 0..num_buy_orders {
            buy_orders.push( (1./PARAMETERS.b) *(1.+rand::random::<f64>()*( (100.*PARAMETERS.b).exp() - 1.)).ln());
        }

        let mut sell_orders: Vec<f64> = Vec::new();
        for _ in 0..num_sell_orders {
            sell_orders.push(100. -(1./PARAMETERS.a) *(1. - rand::random::<f64>()).ln());
        }

        let bid_ask_spread = sell_orders.iter().min_by(|a, b| a.total_cmp(b)).unwrap() - buy_orders.iter().max_by(|a, b| a.total_cmp(b)).unwrap();
        spreads.push(bid_ask_spread); 

    } 
    plot_samples_histogram(&spreads,10000,"spreads.png").unwrap();

}

fn plot_samples_histogram(samples: &[f64], bins: usize, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    if samples.is_empty() {
        return Err("Sample vector is empty".into());
    }

    let root = BitMapBackend::new(filename, (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let min = samples.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = samples.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let bin_width = (max - min) / bins as f64;
    let total_samples = samples.len() as f64;

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .caption("Probability Density of Bid-Ask Spread", ("serif", 30))
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(0.0..6.0, 0.0..1.0)?;

    chart
        .configure_mesh()
        .x_labels(20)
        .y_labels(20)
        .x_desc("Bid-Ask Spread")
        .y_desc("Density")
        .label_style(("serif", 20).into_font())
        .axis_style(BLACK) // thin black axes
        .light_line_style(RGBColor(220, 220, 220)) // subtle grid lines
        .draw()?;


    let mut counts = vec![0usize; bins];
    for &x in samples {
        let mut bin = ((x - min) / bin_width) as usize;
        if bin >= bins { bin = bins - 1; }
        counts[bin] += 1;
    }

    for (i, &count) in counts.iter().enumerate() {
        let x0 = min + i as f64 * bin_width;
        let x1 = x0 + bin_width;
        let y1 = count as f64 / (total_samples * bin_width); // normalize
        chart.draw_series(std::iter::once(
                Rectangle::new([(x0, 0.0), (x1, y1)], BLUE.filled())
        ))?;
    }

    Ok(())
}


