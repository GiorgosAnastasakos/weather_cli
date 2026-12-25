cargo build --release   
sudo cp target/release/weather_cli  /usr/bin/   

weather_cli --help   
Get current weather and 5-day forecast for a city (Athens by default)   

Usage: weather_cli [OPTIONS]   

  
Options:  
  -c, --city <CITY>            City name (for display only) [default: Athens]  
  -a, --latitude <LATITUDE>    Latitude of the city [default: 37.9838]  
  -o, --longitude <LONGITUDE>  Longitude of the city [default: 23.7275]  
  -d, --days <DAYS>            Number of forecast days (1-16) [default: 5]  
      --timezone <TIMEZONE>    Timezone (default: Europe/Athens) [default: Europe/Athens]  
  -p, --plot                   Generate PNG plots of the forecast  
      --plot-dir <PLOT_DIR>    Output directory for plots (default: plots) [default: plots]  
  -h, --help                   Print help  
  -V, --version                Print version  
  
  plots example
  
  ![Condition forecast](./forecast_conditions.png)
  ![Temperature forecast](./forecast_temperature.png)
  
╔═══════════════════════════════════════════╗   
║ CURRENT WEATHER - Athens (Attica, Greece) ║   
╠═══════════════════════════════════════════╣   
║ 🕐 Time (local):     2026-12-25T10:45     ║   
║ 🌡️ Temperature:      11.9 °C              ║   
║ 🤔 Feels like:       10.7 °C              ║   
║ 💧 Humidity:         72 %                 ║   
║ 📊 Pressure (MSL):   1013.6 hPa           ║   
║ ☁️ Cloud cover:       80 %                 ║   
║ ☁️ Condition:        Overcast              ║   
║ 🌧️ Precipitation:    0.0 mm               ║   
║ 💨 Wind speed:        2.5 km/h            ║   
║ 🧭 Wind direction:   360° (N)             ║   
║ ☀️ Daylight:          Yes                  ║   
╚═══════════════════════════════════════════╝   
   
╔══════════════════════════════════════════════════════════════════════════════════════════╗  
║ 5-DAY FORECAST - Athens (Attica, Greece)                                                 ║  
╠══════════════╦══════════════════╦═══════════════╦═══════════════╦════════════════════════╣  
║ Date         ║ Condition        ║ Max / Min     ║ Feels H/L     ║ Precip / Wind / Gusts  ║   
╠══════════════╬══════════════════╬═══════════════╬═══════════════╬════════════════════════╣  
║ 2026-12-25   ║ 🌧️ Slight rain   ║ 13.7 / 8.5    ║ 12.5 / 7.0    ║ 0.2mm / 5.6 NE 13.7    ║  
║ 2026-12-26   ║ 🌧️ Slight rai... ║ 11.2 / 8.7    ║ 9.4 / 5.7     ║ 16.3mm / 22.6 NNE 54.0 ║  
║ 2026-12-27   ║ ☁️ Overcast       ║ 11.7 / 6.5    ║ 8.7 / 4.8     ║ 0.0mm / 19.7 NNE 48.2  ║  
║ 2026-12-28   ║ ⛅ Partly cloudy ║ 13.2 / 4.3    ║ 11.0 / 2.0    ║ 0.0mm / 5.7 N 16.6     ║  
║ 2026-12-29   ║ 🌤️ Mainly clear  ║ 14.3 / 3.5    ║ 12.6 / 0.9    ║ 0.0mm / 5.9 NE 13.3    ║  
║ 2026-12-30   ║ ⛅ Partly cloudy ║ 13.7 / 2.8    ║ 11.6 / 0.1    ║ 0.0mm / 6.8 NE 14.0    ║  
╚══════════════╩══════════════════╩═══════════════╩═══════════════╩════════════════════════╝  
  
Generating plots...
✅ Temperature plot saved to plots/forecast_temperature.png
✅ Conditions plot saved to plots/forecast_conditions.png
