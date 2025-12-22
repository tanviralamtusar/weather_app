mod api;
mod models;

use clap::Parser;
use colored::*;
use std::error::Error;

/// A simple CLI weather application
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// City name to get weather for
    #[arg(short, long)]
    city: String,

    /// Temperature unit (celsius or fahrenheit)
    #[arg(short, long, default_value = "celsius")]
    unit: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok();
    
    let args = Args::parse();
    
    println!("\n{}", "🌤️  Weather App".bright_cyan().bold());
    println!("{}\n", "━".repeat(40).bright_black());
    
    let api_key = std::env::var("OPENWEATHER_API_KEY")
        .expect("Please set OPENWEATHER_API_KEY environment variable in .env file");
    
    let units = match args.unit.to_lowercase().as_str() {
        "fahrenheit" | "f" => "imperial",
        _ => "metric",
    };
    
    println!("{} {}\n", "📍 Fetching weather for:".bright_yellow(), args.city.white().bold());
    
    match api::fetch_weather(&args.city, &api_key, units).await {
        Ok(weather) => {
            display_weather(&weather, units);
        }
        Err(e) => {
            eprintln!("{} {}", "❌ Error:".bright_red().bold(), e);
        }
    }
    
    Ok(())
}

fn display_weather(weather: &models::WeatherResponse, units: &str) {
    let temp_unit = if units == "imperial" { "°F" } else { "°C" };
    let speed_unit = if units == "imperial" { "mph" } else { "m/s" };
    
    println!("{}", "┌────────────────────────────────────────┐".bright_blue());
    println!("{} {:<36} {}", "│".bright_blue(), 
        format!("📍 {}, {}", weather.name, weather.sys.country).white().bold(),
        "│".bright_blue());
    println!("{}", "├────────────────────────────────────────┤".bright_blue());
    
    // Weather condition
    if let Some(condition) = weather.weather.first() {
        let emoji = get_weather_emoji(&condition.main);
        println!("{} {:<36} {}", "│".bright_blue(),
            format!("{} {}", emoji, condition.description).bright_white(),
            "│".bright_blue());
    }
    
    println!("{}", "├────────────────────────────────────────┤".bright_blue());
    
    // Temperature
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("🌡️  Temperature: {:.1}{}", weather.main.temp, temp_unit).bright_green(),
        "│".bright_blue());
    
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("   Feels like:  {:.1}{}", weather.main.feels_like, temp_unit).green(),
        "│".bright_blue());
    
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("   Min: {:.1}{}  Max: {:.1}{}", 
            weather.main.temp_min, temp_unit, 
            weather.main.temp_max, temp_unit).green(),
        "│".bright_blue());
    
    println!("{}", "├────────────────────────────────────────┤".bright_blue());
    
    // Other details
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("💧 Humidity:    {}%", weather.main.humidity).bright_cyan(),
        "│".bright_blue());
    
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("💨 Wind:        {:.1} {}", weather.wind.speed, speed_unit).bright_cyan(),
        "│".bright_blue());
    
    println!("{} {:<36} {}", "│".bright_blue(),
        format!("🔽 Pressure:    {} hPa", weather.main.pressure).bright_cyan(),
        "│".bright_blue());
    
    if let Some(visibility) = weather.visibility {
        println!("{} {:<36} {}", "│".bright_blue(),
            format!("👁️  Visibility:  {} km", visibility / 1000).bright_cyan(),
            "│".bright_blue());
    }
    
    println!("{}", "└────────────────────────────────────────┘".bright_blue());
    println!();
}

fn get_weather_emoji(condition: &str) -> &str {
    match condition.to_lowercase().as_str() {
        "clear" => "☀️",
        "clouds" => "☁️",
        "rain" | "drizzle" => "🌧️",
        "thunderstorm" => "⛈️",
        "snow" => "❄️",
        "mist" | "fog" | "haze" => "🌫️",
        _ => "🌤️",
    }
}
