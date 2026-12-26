A quick cli weather tool for current and forecast updates up to 15 days written in Rust.

## Install with Cargo:
cargo build --release   
sudo cp target/release/weather_cli  /usr/bin/   

weather_cli --help   
Get current weather and up to 15 day forecast for a city.   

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
  
  weather_cli -c "Athens" -p -d 15  
  
  ![cli_env](./weather_cli.png)     
  ![Condition forecast](./plots/forecast_conditions.png)   
  ![Temperature forecast](./plots/forecast_temperature.png)   
  
