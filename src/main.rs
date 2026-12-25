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

/// Compass direction from degrees (16-point rose)
fn compass_direction(deg: f64) -> &'static str {
    let dirs = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE",
                "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
    let idx = ((deg / 360.0) * 16.0).round() as usize;
    dirs[idx % 16]
}

/// Weather icon emoji mapping based on Open-Meteo weather codes
fn weather_emoji(code: i32) -> &'static str {
    match code {
        0 => "☀️",      // Clear sky
        1 => "🌤️",      // Mainly clear
        2 => "⛅",      // Partly cloudy
        3 => "☁️",      // Overcast
        45 => "🌫️",     // Fog
        51 => "🌦️",     // Light drizzle
        53 => "🌦️",     // Moderate drizzle
        55 => "🌧️",     // Dense drizzle
        61 => "🌧️",     // Slight rain
        63 => "🌧️",     // Moderate rain
        65 => "🌧️",     // Heavy rain
        71 => "🌨️",     // Slight snow fall
        73 => "🌨️",     // Moderate snow fall
        75 => "🌨️",     // Heavy snow fall
        80 => "🌧️",     // Slight rain showers
        85 => "🌨️",     // Slight snow showers
        95 => "⛈️",     // Thunderstorm
        96 => "⛈️",     // Thunderstorm with slight hail
        99 => "⛈️",     // Thunderstorm with heavy hail
        _ => "🌀",     // Unknown
    }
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
    /// City name (auto-geocoded to lat/lon/timezone)
    #[arg(short, long, default_value = "Athens")]
    city: String,

    /// Latitude (overrides geocoding)
    #[arg(short = 'a', long)]
    latitude: Option<f64>,

    /// Longitude (overrides geocoding)
    #[arg(short = 'o', long)]
    longitude: Option<f64>,

    /// Number of forecast days (1-15)
    #[arg(short, long, default_value = "5")]
    days: u8,

    /// Timezone (overrides geocoding)
    #[arg(long)]
    timezone: Option<String>,

    /// Generate PNG plots of the forecast
    #[arg(short = 'p', long)]
    plot: bool,

    /// Output directory for plots
    #[arg(long, default_value = "plots")]
    plot_dir: String,
}

// ---- Geocoding (Open-Meteo Geocoding API) ----

#[derive(Deserialize, Debug)]
struct GeoResult {
    name: String,
    latitude: f64,
    longitude: f64,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    country: Option<String>,
    #[serde(default)]
    admin1: Option<String>,
}

#[derive(Deserialize, Debug)]
struct GeoResponse {
    #[serde(default)]
    results: Option<Vec<GeoResult>>,
}

struct Location {
    name: String,
    latitude: f64,
    longitude: f64,
    timezone: String,
}

fn geocode_city(client: &Client, city: &str) -> Result<Location> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=10&language=en&format=json",
        urlencoding::encode(city)
    );

    let resp: GeoResponse = client
        .get(&url)
        .header("User-Agent", "weather-cli/0.1")
        .send()
        .context("failed to send request to geocoding API")?
        .error_for_status()
        .context("geocoding API returned an error status")?
        .json()
        .context("failed to parse geocoding JSON response")?;

    let results = resp
        .results
        .context(format!("no geocoding results found for city '{}'", city))?;

    let best = results
        .first()
        .context(format!("no geocoding results found for city '{}'", city))?;

    let name = match (&best.country, &best.admin1) {
        (Some(country), Some(admin1)) => format!("{} ({}, {})", best.name, admin1, country),
        (Some(country), None) => format!("{} ({})", best.name, country),
        (None, _) => best.name.clone(),
    };

    println!("📍 Geocoded '{}' -> {} ({:.4}, {:.4})", city, name, best.latitude, best.longitude);

    Ok(Location {
        name,
        latitude: best.latitude,
        longitude: best.longitude,
        timezone: best.timezone.clone().unwrap_or_else(|| "auto".to_string()),
    })
}

fn resolve_location(client: &Client, args: &Args) -> Result<Location> {
    match (args.latitude, args.longitude) {
        (Some(lat), Some(lon)) => Ok(Location {
            name: args.city.clone(),
            latitude: lat,
            longitude: lon,
            timezone: args.timezone.clone().unwrap_or_else(|| "auto".to_string()),
        }),
        (None, None) => {
            let loc = geocode_city(client, &args.city)?;
            Ok(Location {
                timezone: args.timezone.clone().unwrap_or(loc.timezone),
                ..loc
            })
        }
        _ => anyhow::bail!("provide BOTH --latitude and --longitude, or neither (to auto-geocode the city)"),
    }
}

fn build_url(loc: &Location, days: u8) -> String {
    let current_vars = [
        "temperature_2m", "relative_humidity_2m", "apparent_temperature",
        "is_day", "precipitation", "rain", "showers", "snowfall",
        "weather_code", "cloud_cover", "pressure_msl", "surface_pressure",
        "wind_speed_10m", "wind_direction_10m",
    ];
    let daily_vars = [
        "weather_code", "temperature_2m_max", "temperature_2m_min",
        "apparent_temperature_max", "apparent_temperature_min",
        "sunrise", "sunset", "precipitation_sum", "rain_sum",
        "showers_sum", "snowfall_sum", "precipitation_hours",
        "wind_speed_10m_max", "wind_gusts_10m_max", "wind_direction_10m_dominant",
    ];

    format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current={}&daily={}&timezone={}&forecast_days={}",
        loc.latitude,
        loc.longitude,
        current_vars.join(","),
        daily_vars.join(","),
        urlencoding::encode(&loc.timezone),
        days + 1 // include today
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

/// Display width of a string in terminal columns (emoji = 2 cols, variation selectors = 0)
fn display_width(s: &str) -> usize {
    let mut width = 0;
    for c in s.chars() {
        let cp = c as u32;
        if cp == 0xFE0F || cp == 0x200D {
            continue; // variation selector / zero-width joiner
        }
        if (0x1F300..=0x1FAFF).contains(&cp)
            || (0x2600..=0x27BF).contains(&cp)
            || (0x2B00..=0x2BFF).contains(&cp)
        {
            width += 2;
        } else {
            width += 1;
        }
    }
    width
}

/// Pad a string on the right to reach the target display width
fn pad_to(s: &str, target: usize) -> String {
    let w = display_width(s);
    if w < target {
        format!("{}{}", s, " ".repeat(target - w))
    } else {
        s.to_string()
    }
}

fn print_current(city: &str, current: &CurrentWeather) {
    let icon = weather_emoji(current.weather_code);
    let desc = weather_code_description(current.weather_code);

    // Build all rows; inner box width is derived from the widest row
    let rows = vec![
        format!("CURRENT WEATHER - {}", city),
        format!("🕐 Time (local):     {}", current.time),
        format!("🌡️ Temperature:      {:.1} °C", current.temperature_2m),
        format!("🤔 Feels like:       {:.1} °C", current.apparent_temperature),
        format!("💧 Humidity:         {:.0} %", current.relative_humidity_2m),
        format!("📊 Pressure (MSL):   {:.1} hPa", current.pressure_msl),
        format!("☁️ Cloud cover:       {:.0} %", current.cloud_cover),
        format!("{} Condition:        {}", icon, desc),
        format!("🌧️ Precipitation:    {:.1} mm", current.precipitation),
        format!("💨 Wind speed:        {:.1} km/h", current.wind_speed_10m),
        format!("🧭 Wind direction:   {:.0}° ({})", current.wind_direction_10m, compass_direction(current.wind_direction_10m)),
        format!("☀️ Daylight:          {}", if current.is_day == 1 { "Yes" } else { "No" }),
    ];

    // Inner width = widest row + 2 columns of margin
    let inner = rows.iter().map(|r| display_width(r)).max().unwrap_or(40) + 2;

    println!();
    println!("╔{}╗", "═".repeat(inner));
    // Header row
    println!("║ {}║", pad_to(&rows[0], inner - 1));
    println!("╠{}╣", "═".repeat(inner));
    // Data rows
    for row in &rows[1..] {
        println!("║ {}║", pad_to(row, inner - 1));
    }
    println!("╚{}╝", "═".repeat(inner));
}

fn print_forecast(city: &str, daily: &DailyForecast, days: u8) {
    // Fixed column widths (display columns, emoji-aware padding applied per cell)
    let widths: [usize; 5] = [12, 16, 13, 13, 22];
    let headers = ["Date", "Condition", "Max / Min", "Feels H/L", "Precip / Wind / Gusts"];

    // Compute total inner width: each cell is " content " (width + 2), plus 4 inner ║ separators
    let table_inner: usize = widths.iter().map(|w| w + 2).sum::<usize>() + 4;

    // Title row, truncated if the city name is too long
    let mut title = format!("{}-DAY FORECAST - {}", days, city);
    while display_width(&title) > table_inner {
        let shorter: String = city.chars().take(city.chars().count().saturating_sub(1)).collect();
        title = format!("{}-DAY FORECAST - {}...", days, shorter);
        if shorter.is_empty() { break; }
    }

    let cell = |s: &str, w: usize| -> String { format!(" {} ", pad_to(s, w)) };
    let bar_row = |left: &str, mid: &str, right: &str| -> String {
        let mut s = String::from(left);
        for (i, w) in widths.iter().enumerate() {
            if i > 0 { s.push_str(mid); }
            s.push_str(&"═".repeat(w + 2));
        }
        s.push_str(right);
        s
    };

    println!();
    println!("╔{}╗", "═".repeat(table_inner));
    println!("║ {}║", pad_to(&title, table_inner - 1));
    println!("{}", bar_row("╠", "╦", "╣"));

    // Header row
    let mut header = String::from("║");
    for (i, h) in headers.iter().enumerate() {
        if i > 0 { header.push('║'); }
        header.push_str(&cell(h, widths[i]));
    }
    header.push('║');
    println!("{}", header);
    println!("{}", bar_row("╠", "╬", "╣"));

    // Data rows
    let count = daily.time.len().min((days + 1) as usize);
    for i in 0..count {
        let date = daily.time[i].clone();
        let cond_raw = weather_code_description(daily.weather_code[i]);
        let cond_emoji = weather_emoji(daily.weather_code[i]);
        let cond = if cond_raw.len() > 13 {
            format!("{} {}", cond_emoji, format!("{}...", &cond_raw[..10]))
        } else {
            format!("{} {}", cond_emoji, cond_raw)
        };
        let temps = format!("{:.1} / {:.1}", daily.temperature_2m_max[i], daily.temperature_2m_min[i]);
        let feels = format!("{:.1} / {:.1}", daily.apparent_temperature_max[i], daily.apparent_temperature_min[i]);
        let wind_dir = compass_direction(daily.wind_direction_10m_dominant[i]);
        let wind = format!("{:.1}mm / {:.1} {} {:.1}",
                           daily.precipitation_sum[i],
                           daily.wind_speed_10m_max[i], wind_dir,
                           daily.wind_gusts_10m_max[i]);

        let mut row = String::from("║");
        for (j, val) in [date, cond, temps, feels, wind].iter().enumerate() {
            if j > 0 { row.push('║'); }
            row.push_str(&cell(val, widths[j]));
        }
        row.push('║');
        println!("{}", row);
    }
    println!("{}", bar_row("╚", "╩", "╝"));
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

    // Resolve location (geocode if lat/lon not given)
    let location = resolve_location(&client, &args)?;

    let url = build_url(&location, args.days);

    println!("Fetching weather for {} ({:.4}, {:.4})...", location.name, location.latitude, location.longitude);
    println!("URL: {}", url);

    let weather = fetch_weather(&client, &url)?;

    print_current(&location.name, &weather.current);
    print_forecast(&location.name, &weather.daily, args.days);

    if args.plot {
        let plot_dir_path = Path::new(&args.plot_dir);
        fs::create_dir_all(plot_dir_path)?;

        println!("
Generating plots...");
        plot_temperature(&location.name, &weather.daily, plot_dir_path)?;
        plot_conditions(&location.name, &weather.daily, plot_dir_path)?;
    }

    Ok(())
}
