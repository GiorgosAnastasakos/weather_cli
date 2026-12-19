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
  
