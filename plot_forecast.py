#!/usr/bin/env python3
"""
Plot weather forecast from Open-Meteo API.
This script fetches the 5-day forecast and creates temperature plots.
"""

import matplotlib.pyplot as plt
import matplotlib.dates as mdates
from datetime import datetime
import requests
import sys

# Open-Meteo API endpoint with same parameters as the Rust CLI
API_URL = "https://api.open-meteo.com/v1/forecast"
PARAMS = {
    "latitude": 37.9838,
    "longitude": 23.7275,
    "current": "temperature_2m,relative_humidity_2m,apparent_temperature,is_day,precipitation,weather_code",
    "daily": "weather_code,temperature_2m_max,temperature_2m_min,apparent_temperature_max,apparent_temperature_min,sunrise,sunset,precipitation_sum,wind_speed_10m_max,wind_gusts_10m_max",
    "timezone": "Europe/Athens",
    "forecast_days": 5
}

WEATHER_CODE_DESC = {
    0: "Clear sky",
    1: "Mainly clear",
    2: "Partly cloudy",
    3: "Overcast",
    45: "Fog",
    51: "Light drizzle",
    53: "Moderate drizzle",
    55: "Dense drizzle",
    61: "Slight rain",
    63: "Moderate rain",
    65: "Heavy rain",
    71: "Slight snow fall",
    73: "Moderate snow fall",
    75: "Heavy snow fall",
    80: "Slight rain showers",
    85: "Slight snow showers",
    95: "Thunderstorm",
}


def fetch_weather():
    """Fetch weather data from Open-Meteo API."""
    try:
        resp = requests.get(API_URL, params=PARAMS, timeout=30)
        resp.raise_for_status()
        return resp.json()
    except requests.exceptions.RequestException as e:
        print(f"Error fetching weather data: {e}")
        sys.exit(1)


def parse_date(date_str):
    """Parse ISO date string to datetime."""
    try:
        return datetime.fromisoformat(date_str)
    except (ValueError, TypeError):
        return datetime.strptime(date_str, "%Y-%m-%d")


def plot_temperatures(data):
    """Create temperature forecast plot."""
    daily = data["daily"]
    
    dates = [parse_date(d) for d in daily["time"]]
    max_temps = daily["temperature_2m_max"]
    min_temps = daily["temperature_2m_min"]
    apparent_max = daily["apparent_temperature_max"]
    apparent_min = daily["apparent_temperature_min"]
    
    fig, ax = plt.subplots(figsize=(12, 6))
    
    # Plot max and min temperatures
    ax.plot(dates, max_temps, 'r-o', label='Max Temp', markersize=4, linewidth=2)
    ax.plot(dates, min_temps, 'b-s', label='Min Temp', markersize=4, linewidth=2)
    
    # Plot apparent temperature range as shaded area
    ax.fill_between(dates, min_temps, max_temps, color='lightblue', alpha=0.3, label='Temp Range')
    
    # Add apparent temperature as secondary markers
    ax.scatter(dates, apparent_max, marker='^', color='red', s=60, label='Feels Like Max', zorder=5)
    ax.scatter(dates, apparent_min, marker='v', color='blue', s=60, label='Feels Like Min', zorder=5)
    
    ax.set_title("5-Day Temperature Forecast - Athens, Greece", fontsize=14, fontweight='bold')
    ax.set_ylabel("Temperature (°C)", fontsize=12)
    ax.grid(True, alpha=0.3)
    ax.legend(fontsize=10)
    
    # Format x-axis dates
    ax.xaxis.set_major_formatter(mdates.DateFormatter('%a %b %d'))
    ax.xaxis.set_major_locator(mdates.DayLocator())
    plt.xticks(rotation=45)
    
    plt.tight_layout()
    plt.savefig("forecast_temperature.png", dpi=150, bbox_inches='tight')
    print("✅ Temperature plot saved as 'forecast_temperature.png'")


def plot_conditions(data):
    """Create weather conditions bar chart."""
    daily = data["daily"]
    
    dates = [parse_date(d) for d in daily["time"]]
    codes = daily["weather_code"]
    precipitation = daily["precipitation_sum"]
    
    fig, (ax1, ax2) = plt.subplots(2, 1, figsize=(12, 8), height_ratios=[2, 1])
    
    # Top: Condition descriptions as text
    for i, code in enumerate(codes):
        desc = WEATHER_CODE_DESC.get(code, "Unknown")
        color = 'blue' if code < 50 else 'gray' if code < 70 else 'orange'
        ax1.text(0.02, 0.9 - 0.15*i, f"{dates[i].strftime('%b %d')}: {desc}", 
                 transform=ax1.transAxes, fontsize=10, verticalalignment='top',
                 bbox=dict(boxstyle='round', facecolor='lightyellow', alpha=0.8))
    
    ax1.set_title("Weather Conditions (5-Day Forecast)", fontsize=13, fontweight='bold')
    ax1.set_ylabel("Condition", fontsize=10)
    ax1.set_yticks([])
    
    # Bottom: Precipitation bars
    bars = ax2.bar(dates, precipitation, color='skyblue', alpha=0.7, edgecolor='navy')
    ax2.set_ylabel("Precipitation (mm)", fontsize=10)
    ax2.set_title("Daily Precipitation", fontsize=11)
    ax2.grid(True, alpha=0.3, axis='y')
    
    # Add value labels on bars
    for bar in bars:
        height = bar.get_height()
        if height > 0:
            ax2.text(bar.get_x() + bar.get_width()/2., height,
                     f'{height:.1f}mm', ha='center', va='bottom', fontsize=8)
    
    ax2.xaxis.set_major_formatter(mdates.DateFormatter('%a %b %d'))
    ax2.xaxis.set_major_locator(mdates.DayLocator())
    plt.xticks(rotation=45)
    
    plt.tight_layout()
    plt.savefig("forecast_conditions.png", dpi=150, bbox_inches='tight')
    print("✅ Conditions plot saved as 'forecast_conditions.png'")


def main():
    print("🌤️  Fetching weather forecast data...")
    data = fetch_weather()
    
    print(f"📅 Forecast for {len(data['daily']['time'])} days")
    print()
    
    # Generate plots
    plot_temperatures(data)
    plot_conditions(data)
    
    print("\n📊 Plots generated successfully!")
    print("   - forecast_temperature.png: Max/Min/Feels-like temperatures")
    print("   - forecast_conditions.png: Weather conditions + precipitation")


if __name__ == "__main__":
    main()
