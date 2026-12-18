fn plot_conditions(city: &str, daily: &DailyForecast, out_dir: &Path) -> Result<()> {
    let path = out_dir.join("forecast_conditions.png");
    let root = BitMapBackend::new(&path, (1024, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let dates: Vec<NaiveDate> = daily
        .time
        .iter()
        .map(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .collect::<Result<_, _>>()
        .context("failed to parse forecast dates")?;

    let x_min = dates.first().copied().unwrap();
    let x_max = dates.last().copied().unwrap();

    let max_precip = daily.precipitation_sum.iter().cloned().fold(0.0, f64::max);
    let max_wind = daily
        .wind_speed_10m_max
        .iter()
        .chain(daily.wind_gusts_10m_max.iter())
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);

    let areas = root.split_by_breakpoints([560], [10]);

    // ---- Top: precipitation bars ----
    let mut precip_chart = ChartBuilder::on(&areas[0])
        .caption(format!("Precipitation Forecast - {}", city), ("sans-serif", 24))
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(x_min..x_max, 0.0..(max_precip * 1.2 + 0.1))?;

    precip_chart.configure_mesh()
        .x_labels(dates.len())
        .x_label_formatter(&|d: &NaiveDate| format!("{}", d.format("%a %d")));

    // Draw precipitation bars
    let max_precip_val = *precip_chart.y_range().0.max().unwrap_or(0.0);
    let bar_width = 10.0;
    let gap = 5.0;
    for (i, &precip) in daily.precipitation_sum.iter().enumerate() {
        let x = areas[0].x_range().0.min() + (i as f64) * (bar_width + gap);
        let y = areas[0].y_range().0.min() + (1.0 - precip / max_precip_val) * areas[0].y_range().1.max();
        let bar_height = (precip / max_precip_val) * areas[0].y_range().1.max();
        precip_chart.draw_series(BarSeries::new(
            [(x, y), (x + bar_width, y), (x + bar_width, y + bar_height), (x, y + bar_height)],
            bar_width,
            SKYBLUE,
        ))?;
    }

    // ---- Bottom: wind and gusts ----
    let mut wind_chart = ChartBuilder::on(&areas[1])
        .caption(format!("Wind Forecast - {}", city), ("sans-serif", 24))
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(x_min..x_max, 0.0..(max_wind * 1.2 + 0.1))?;

    wind_chart.configure_mesh()
        .x_labels(dates.len())
        .x_label_formatter(&|d: &NaiveDate| format!("{}", d.format("%a %d")));

    // Draw wind speed bars
    let wind_max_val = *wind_chart.y_range().0.max().unwrap_or(0.0);
    for (i, &speed) in daily.wind_speed_10m_max.iter().enumerate() {
        let x = areas[1].x_range().0.min() + (i as f64) * (bar_width + gap);
        let y = areas[1].y_range().0.min() + (1.0 - speed / wind_max_val) * areas[1].y_range().1.max();
        let bar_height = (speed / wind_max_val) * areas[1].y_range().1.max();
        wind_chart.draw_series(BarSeries::new(
            [(x, y), (x + bar_width, y), (x + bar_width, y + bar_height), (x, y + bar_height)],
            bar_width,
            LIGHTSTEELBLUE,
        ))?;
    }

    // Draw gusts bars (dashed pattern)
    for (i, &gust) in daily.wind_gusts_10m_max.iter().enumerate() {
        let x = areas[1].x_range().0.min() + (i as f64) * (bar_width + gap);
        let y = areas[1].y_range().0.min() + (1.0 - gust / wind_max_val) * areas[1].y_range().1.max();
        let bar_height = (gust / wind_max_val) * areas[1].y_range().1.max();
        wind_chart.draw_series(BarSeries::new(
            [(x, y), (x + bar_width, y), (x + bar_width, y + bar_height), (x, y + bar_height)],
            bar_width,
            ORANGE,
        ))?;
    }

    // ---- Legend ----
    let legend_x = x_max - 200.0;
    let mut y_pos = areas[1].y_range().0.min() + 20.0;
    precip_chart.draw_series(LineSeries::new(
        [(legend_x, y_pos), (legend_x + 10.0, y_pos)],
        SKYBLUE,
    ))?.label("Precipitation");
    y_pos += 15.0;

    wind_chart.draw_series(LineSeries::new(
        [(legend_x, y_pos), (legend_x + 10.0, y_pos)],
        LIGHTSTEELBLUE,
    ))?.label("Wind Speed");
    y_pos += 15.0;

    wind_chart.draw_series(LineSeries::new(
        [(legend_x, y_pos), (legend_x + 10.0, y_pos)],
        ORANGE,
    ))?.label("Wind Gusts");

    // Final touches
    root.present().context("failed to save conditions plot")?;
    println!("✅ Conditions plot saved to {}", path.display());
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.days < 1 || args.days > 15 {
        anyhow::bail!("Days must be between 1 and 15");
    }

    let client = Client::new();
    let url = build_url(&args);

    println!("Fetching weather for {} ({:.4}, {:.4})...", args.city, args.latitude, args.longitude);
    println!("URL: {}", url);

    let weather = fetch_weather(&client, &url)?;

    print_current(&args.city, &weather.current);
    print_forecast(&weather.daily);

    if args.plot {
        let plot_dir_path = Path::new(&args.plot_dir);
        std::fs::create_dir_all(plot_dir_path)?;

        println!("
Generating plots...");
        plot_temperature(&args.city, &weather.daily, plot_dir_path)?;
        plot_conditions(&args.city, &weather.daily, plot_dir_path)?;
    }

    Ok(())
}
