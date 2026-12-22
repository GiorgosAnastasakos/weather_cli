use anyhow::{Context, Result};
use clap::Parser;
use plotters::prelude::ShapeStyle;
use plotters::prelude::*;
use chrono::NaiveDate;

use reqwest::blocking::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::fs;

// Open-Meteo weather codes -> human-readable descriptions
fn weather_code_description(code: i32) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 => "Fog",
        48 => "Depositing rime fog",
        51 => "Light drizzle",
        53 => "Moderate drizzle",
        55 => "Dense drizzle",
        56 => "Light freezing drizzle",
        57 => "Dense freezing drizzle",
        61 => "Slight rain",
        63 => "Moderate rain",
        65 => "Heavy rain",
        66 => "Light freezing rain",
        67 => "Heavy freezing rain",
        71 => "Slight snow fall",
        73 => "Moderate snow fall",
        75 => "Heavy snow fall",
        77 => "Snow grains",
        80 => "Slight rain showers",
        81 => "Moderate rain showers",
        82 => "Violent rain showers",
        85 => "Slight snow showers",
        86 => "Heavy snow showers",
        95 => "Thunderstorm",
        96 => "Thunderstorm with slight hail",
        99 => "Thunderstorm with heavy hail",
        _ => "Unknown",
    }
}

fn compass_direction(deg: f64) -> &'static str {
    let dirs = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
    let idx = ((deg / 360.0) * 16.0).round() as usize;
    dirs[idx % 16]
}


#[derive(Deserialize, Debug)]
struct CurrentWeather {
    temperature_2m: f64,
    relative_humidity_2m: f64,
    apparent_temperature: f64,
    is_day: i32,
    precipitation: f64,
    rain: f64,
    showers: f64,
    snowfall: f64,
    weather_code: i32,
    cloud_cover: f64,
    pressure_msl: f64,
    surface_pressure: f64,
    wind_speed_10m: f64,
    wind_direction_10m: f64,
    time: String,
}

#[derive(Deserialize, Debug)]
struct DailyForecast {
    time: Vec<String>,
    weather_code: Vec<i32>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    apparent_temperature_max: Vec<f64>,
    apparent_temperature_min: Vec<f64>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
    precipitation_sum: Vec<f64>,
    rain_sum: Vec<f64>,
    showers_sum: Vec<f64>,
    snowfall_sum: Vec<f64>,
    precipitation_hours: Vec<f64>,
    wind_speed_10m_max: Vec<f64>,
    wind_gusts_10m_max: Vec<f64>,
    wind_direction_10m_dominant: Vec<f64>,
}

#[derive(Deserialize, Debug)]
struct WeatherResponse {
    latitude: f64,
    longitude: f64,
    generationtime_ms: f64,
    utc_offset_seconds: i32,
    timezone: String,
    timezone_abbreviation: String,
    elevation: f64,
    current_units: HashMap<String, String>,
    current: CurrentWeather,
    daily_units: HashMap<String, String>,
    daily: DailyForecast,
}

#[derive(Parser, Debug)]
#[command(author, version, about = "Get current weather and 5-day forecast for a city (Athens by default)", long_about = None)]
struct Args {
    /// City name (for display only)
    #[arg(short, long, default_value = "Athens")]
    city: String,

    /// Latitude of the city
    #[arg(short = 'a', long, default_value = "37.9838")]
    latitude: f64,

    /// Longitude of the city
    #[arg(short = 'o', long, default_value = "23.7275")]
    longitude: f64,

    /// Number of forecast days (1-16)
    #[arg(short, long, default_value = "5")]
    days: u8,

    /// Timezone (default: Europe/Athens)
    #[arg(long, default_value = "Europe/Athens")]
    timezone: String,

    /// Generate PNG plots of the forecast
    #[arg(short = 'p', long)]
    plot: bool,

    /// Output directory for plots (default: plots)
    #[arg(long, default_value = "plots")]
    plot_dir: String,
}

fn build_url(args: &Args) -> String {
    let current_vars = [
        "temperature_2m",
        "relative_humidity_2m",
        "apparent_temperature",
        "is_day",
        "precipitation",
        "rain",
        "showers",
        "snowfall",
        "weather_code",
        "cloud_cover",
        "pressure_msl",
        "surface_pressure",
        "wind_speed_10m",
        "wind_direction_10m",
    ];
    let daily_vars = [
        "weather_code",
        "temperature_2m_max",
        "temperature_2m_min",
        "apparent_temperature_max",
        "apparent_temperature_min",
        "sunrise",
        "sunset",
        "precipitation_sum",
        "rain_sum",
        "showers_sum",
        "snowfall_sum",
        "precipitation_hours",
        "wind_speed_10m_max",
        "wind_gusts_10m_max",
        "wind_direction_10m_dominant",
    ];

    format!(
        "https://api.open-meteo.com/v1/forecast?\
         latitude={}&longitude={}&\
         current={}&\
         daily={}&\
         timezone={}&\
         forecast_days={}",
        args.latitude,
        args.longitude,
        current_vars.join(","),
        daily_vars.join(","),
        urlencoding::encode(&args.timezone),
        args.days + 1 // include today
    )
}

fn fetch_weather(client: &Client, url: &str) -> Result<WeatherResponse> {
    let resp: WeatherResponse = client
        .get(url)
        .header("User-Agent", "weather-cli/0.1")
        .send()
        .context("failed to send request to Open-Meteo")?
        .error_for_status()
        .context("Open-Meteo returned an error status")?
        .json()
        .context("failed to parse JSON response")?;
    Ok(resp)
}

fn print_current(city: &str, current: &CurrentWeather) {
    println!("\n╔══════════════════════════════════════════════╗");
    println!("║   CURRENT WEATHER - {}                       ║", city);
    println!("╠══════════════════════════════════════════════╣");
    println!("║  Time (local):      {:<28}║", current.time);
    println!("║  Temperature:       {:>5.1} °C               ║", current.temperature_2m);
    println!("║  Feels like:        {:>5.1} °C               ║", current.apparent_temperature);
    println!("║  Humidity:          {:>5.0} %                ║", current.relative_humidity_2m);
    println!("║  Pressure (MSL):    {:>6.1} hPa              ║", current.pressure_msl);
    println!("║  Cloud cover:       {:>5.0} %                ║", current.cloud_cover);
    println!("║  Condition:         {:<28}║", weather_code_description(current.weather_code));
    println!("║  Precipitation:     {:>5.1} mm               ║", current.precipitation);
    println!("║  Rain:              {:>5.1} mm               ║", current.rain);
    println!("║  Showers:           {:>5.1} mm               ║", current.showers);
    println!("║  Snowfall:          {:>5.1} mm               ║", current.snowfall);
    println!("║  Wind speed:        {:>5.1} km/h             ║", current.wind_speed_10m);
    println!("║  Wind direction:    {:>5.0}°                 ║", current.wind_direction_10m);
    println!("║  Daylight:          {:>28}║", if current.is_day == 1 { "Yes" } else { "No" });
    println!("╚══════════════════════════════════════════════╝");
}

fn print_forecast(daily: &DailyForecast) {
    println!("\n╔═══════════════════════════════════════════════════════════════════════════════════════════╗");
    println!("║  5-DAY FORECAST                                                                              ║");
    println!("╠═══════════════╦═══════════════╦═══════════════╦════════════╦══════════════════════════════╣");
    println!("║  Date         ║  Condition    ║  Max / Min    ║  Feels H/L  ║  Precip / Wind / Gusts       ║");
    println!("╠═══════════════╬═══════════════╬═══════════════╬════════════╬══════════════════════════════╣");

    let count = daily.time.len().min(6); // today + 5 days
    for i in 0..count {
        let date = &daily.time[i];
        let cond = weather_code_description(daily.weather_code[i]);
        let max = daily.temperature_2m_max[i];
        let min = daily.temperature_2m_min[i];
        let feel_max = daily.apparent_temperature_max[i];
        let feel_min = daily.apparent_temperature_min[i];
        let precip = daily.precipitation_sum[i];
        let wind_max = daily.wind_speed_10m_max[i];
        let gusts = daily.wind_gusts_10m_max[i];

        // Truncate condition if too long
        let cond = if cond.len() > 13 { format!("{}...", &cond[..10]) } else { cond.to_string() };

        println!(
            "║  {:<12}║  {:<13}║  {:>5.1} / {:<4.1}║  {:>5.1} / {:<5.1}║  {:>5.1}mm / {:>5.1} / {:>5.1}║",
            date, cond, max, min, feel_max, feel_min, precip, wind_max, gusts
        );
    }
    println!("╚═══════════════╩═══════════════╩═══════════════╩════════════╩══════════════════════════════╝");
}

/// Plot temperature (max/min/apparent) over the forecast days
fn plot_temperature(city: &str, daily: &DailyForecast, out_dir: &Path) -> Result<()> {
    let path = out_dir.join("forecast_temperature.png");
    let root = BitMapBackend::new(&path, (1024, 600)).into_drawing_area();
    root.fill(&WHITE)?;

    let dates: Vec<NaiveDate> = daily
        .time
        .iter()
        .map(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d"))
        .collect::<Result<_, _>>()
        .context("failed to parse forecast dates")?;

    let all_temps: Vec<f64> = daily
        .temperature_2m_max
        .iter()
        .chain(daily.temperature_2m_min.iter())
        .chain(daily.apparent_temperature_max.iter())
        .chain(daily.apparent_temperature_min.iter())
        .copied()
        .collect();
    let t_min = all_temps.iter().cloned().fold(f64::INFINITY, f64::min);
    let t_max = all_temps.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    let x_min = dates.first().copied().unwrap();
    let x_max = dates.last().copied().unwrap();

    let mut chart = ChartBuilder::on(&root)
        .caption(format!("Temperature Forecast - {}", city), ("sans-serif", 28))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(
            x_min..x_max,
            (t_min - 2.0).floor()..(t_max + 2.0).ceil(),
        )?;

    chart.configure_mesh()
        .x_labels(dates.len())
        .x_label_formatter(&|d: &NaiveDate| d.format("%a %d").to_string())
        .y_label_formatter(&|y: &f64| format!("{:.0}°C", y))
        .draw()?;

    // Max temperature line (red)
    let max_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.temperature_2m_max.iter()).map(|(d, t)| (*d, *t)).collect();
    // Max temperature line (red, thick)
    let max_style = ShapeStyle {
        color: RED.mix(0.9),
        filled: false,
        stroke_width: 2,
    };
    chart.draw_series(LineSeries::new(max_series.iter().cloned(), max_style))?
        .label("Max Temp")
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], ShapeStyle { color: RED.mix(0.9), filled: false, stroke_width: 2 }));

    // Min temperature line (blue)
    let min_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.temperature_2m_min.iter()).map(|(d, t)| (*d, *t)).collect();
    // Min temperature line (blue, thick)
    let min_style = ShapeStyle {
        color: BLUE.mix(0.9),
        filled: false,
        stroke_width: 2,
    };
    chart.draw_series(LineSeries::new(min_series.iter().cloned(), min_style))?
        .label("Min Temp")
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], ShapeStyle { color: BLUE.mix(0.9), filled: false, stroke_width: 2 }));

    // Apparent max (red circles)
    let apparent_max_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.apparent_temperature_max.iter()).map(|(d, t)| (*d, *t)).collect();
    chart.draw_series(
        apparent_max_series.iter().map(|(d, t)| Circle::new((*d, *t), 5, RED.mix(0.7))),
    )?.label("Feels Max")
    .legend(move |(x, y)| Circle::new((x + 10, y), 5, RED.mix(0.7)));

    // Apparent min (blue circles)
    let apparent_min_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.apparent_temperature_min.iter()).map(|(d, t)| (*d, *t)).collect();
    chart.draw_series(
        apparent_min_series.iter().map(|(d, t)| Circle::new((*d, *t), 5, BLUE.mix(0.7))),
    )?.label("Feels Min")
    .legend(move |(x, y)| Circle::new((x + 10, y), 5, BLUE.mix(0.7)));

    chart.configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .draw()?;

    root.present().context("failed to save temperature plot")?;
    println!("✅ Temperature plot saved to {}", path.display());
    Ok(())
}

/// Plot precipitation, wind speed and gusts per day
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

    let max_precip = daily.precipitation_sum.iter().cloned().fold(0.0f64, f64::max);
    let max_wind = daily
        .wind_speed_10m_max
        .iter()
        .chain(daily.wind_gusts_10m_max.iter())
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);

    // Split into two stacked charts
    // Split into two equal horizontal bands (precip top, wind bottom)
    let areas = root.split_evenly((2, 1));

    // ---- Top: precipitation ----
    let mut precip_chart = ChartBuilder::on(&areas[0])
        .caption(format!("Precipitation Forecast - {}", city), ("sans-serif", 24))
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(x_min..x_max, 0.0..(max_precip * 1.3 + 0.5))?;

    precip_chart.configure_mesh()
        .x_labels(dates.len())
        .x_label_formatter(&|d: &NaiveDate| format!("{}", d.format("%a %d")))
        .y_label_formatter(&|y: &f64| format!("{:.1}mm", y))
        .draw()?;

    // Draw precipitation as line with markers (area-like via line)
    let precip_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.precipitation_sum.iter()).map(|(d, t)| (*d, *t)).collect();
    let precip_style = ShapeStyle { color: RGBColor(135, 206, 235).mix(0.9), filled: false, stroke_width: 2 };
precip_chart.draw_series(LineSeries::new(precip_series.iter().cloned(), precip_style))?
        .label("Precipitation")
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(135, 206, 235)));

    // Draw precipitation points as circles
    precip_chart.draw_series(
        precip_series.iter().map(|(d, t)| Circle::new((*d, *t), 6, RGBColor(135, 206, 235).mix(0.8))),
    )?;

    // ---- Bottom: wind speed and gusts ----
    let mut wind_chart = ChartBuilder::on(&areas[1])
        .caption(format!("Wind Forecast - {}", city), ("sans-serif", 24))
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(x_min..x_max, 0.0..(max_wind * 1.2 + 1.0))?;

    wind_chart.configure_mesh()
        .x_labels(dates.len())
        .x_label_formatter(&|d: &NaiveDate| format!("{}", d.format("%a %d")))
        .y_label_formatter(&|y: &f64| format!("{:.0} km/h", y))
        .draw()?;

    // Draw wind speed (steel blue line + circles)
    let wind_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.wind_speed_10m_max.iter()).map(|(d, t)| (*d, *t)).collect();
    let wind_style = ShapeStyle { color: RGBColor(70, 130, 180).mix(0.9), filled: false, stroke_width: 2 };
wind_chart.draw_series(LineSeries::new(wind_series.iter().cloned(), wind_style))?
        .label("Wind Speed")
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(70, 130, 180)));
    wind_chart.draw_series(
        wind_series.iter().map(|(d, t)| Circle::new((*d, *t), 5, RGBColor(70, 130, 180).mix(0.8))),
    )?;

    // Draw wind gusts (orange line + circles)
    let gust_series: Vec<(NaiveDate, f64)> =
        dates.iter().zip(daily.wind_gusts_10m_max.iter()).map(|(d, t)| (*d, *t)).collect();
    let gust_style = ShapeStyle { color: RGBColor(255, 165, 0).mix(0.9), filled: false, stroke_width: 2 };
wind_chart.draw_series(LineSeries::new(gust_series.iter().cloned(), gust_style))?
        .label("Wind Gusts")
        .legend(move |(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RGBColor(255, 165, 0)));
    wind_chart.draw_series(
        gust_series.iter().map(|(d, t)| Circle::new((*d, *t), 5, RGBColor(255, 165, 0).mix(0.8))),
    )?;

    wind_chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .draw()?;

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
        fs::create_dir_all(plot_dir_path)?;

        println!("\nGenerating plots...");
        plot_temperature(&args.city, &weather.daily, plot_dir_path)?;
        plot_conditions(&args.city, &weather.daily, plot_dir_path)?;
    }

    Ok(())
}
