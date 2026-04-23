use crate::types::BenchmarkMetrics;
use csv::WriterBuilder;
use std::error::Error;

pub struct BenchmarkReporter;

impl BenchmarkReporter {
    pub fn save_to_csv(results: &[BenchmarkMetrics], filename: &str) -> Result<(), Box<dyn Error>> {
        if results.is_empty() {
            println!("No results to save.");
            return Ok(());
        }

        let mut writer = WriterBuilder::new().from_path(filename)?;
        for row in results {
            writer.serialize(row)?;
        }
        writer.flush()?;
        println!("Results saved to {}", filename);
        Ok(())
    }

    pub fn plot_concurrency_sweep(
        csv_filename: &str,
        output_filename: &str,
        should_plot: bool,
    ) -> Result<(), Box<dyn Error>> {
        if !should_plot {
            return Ok(());
        }
        plot_concurrency_sweep_impl(csv_filename, output_filename)
    }
}

fn plot_concurrency_sweep_impl(
    csv_filename: &str,
    output_filename: &str,
) -> Result<(), Box<dyn Error>> {
    use csv::ReaderBuilder;
    use plotters::prelude::*;

    let mut reader = ReaderBuilder::new().from_path(csv_filename)?;
    let mut concurrencies: Vec<i32> = Vec::new();
    let mut tps_list: Vec<f64> = Vec::new();
    let mut p50_list: Vec<f64> = Vec::new();
    let mut p99_list: Vec<f64> = Vec::new();

    for result in reader.deserialize::<BenchmarkMetrics>() {
        let row = result?;
        concurrencies.push(row.concurrency as i32);
        tps_list.push(row.tps);
        p50_list.push(row.latency_p50);
        p99_list.push(row.latency_p99);
    }

    if concurrencies.is_empty() {
        println!("No valid data found to plot.");
        return Ok(());
    }

    let max_conc = *concurrencies.iter().max().unwrap_or(&1);

    let max_tps = tps_list.iter().cloned().fold(0.0_f64, f64::max).max(1.0);
    let max_latency = p99_list.iter().cloned().fold(0.0_f64, f64::max).max(1.0);

    let root = BitMapBackend::new(output_filename, (1000, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let (upper, lower) = root.split_vertically(300);

    let mut tps_chart = ChartBuilder::on(&upper)
        .margin(15)
        .caption("Benchmark: Throughput vs Concurrency", ("sans-serif", 20))
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0..(max_conc + 1), 0f64..(max_tps * 1.1))?;

    tps_chart
        .configure_mesh()
        .x_desc("Concurrency Level")
        .y_desc("Throughput (Tokens/sec)")
        .draw()?;

    tps_chart
        .draw_series(LineSeries::new(
            concurrencies.iter().cloned().zip(tps_list.iter().cloned()),
            &BLUE,
        ))?
        .label("Throughput (TPS)")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE));

    tps_chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .draw()?;

    let mut latency_chart = ChartBuilder::on(&lower)
        .margin(15)
        .caption("Benchmark: Latency vs Concurrency", ("sans-serif", 20))
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0..(max_conc + 1), 0f64..(max_latency * 1.1))?;

    latency_chart
        .configure_mesh()
        .x_desc("Concurrency Level")
        .y_desc("Latency (seconds)")
        .draw()?;

    latency_chart
        .draw_series(LineSeries::new(
            concurrencies.iter().cloned().zip(p50_list.iter().cloned()),
            &RGBColor(255, 127, 0),
        ))?
        .label("P50 Latency")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(255, 127, 0)));

    latency_chart
        .draw_series(LineSeries::new(
            concurrencies.iter().cloned().zip(p99_list.iter().cloned()),
            &RED,
        ))?
        .label("P99 Latency")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED));

    latency_chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .draw()?;

    root.present()?;
    println!("Saving plot to {}...", output_filename);
    println!("Done.");
    Ok(())
}
