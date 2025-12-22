# 🌤️ Weather App

A beautiful CLI weather application built with Rust.

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)

## Features

- 🌡️ Get current weather for any city worldwide
- 🎨 Beautiful colored terminal output
- 📊 Displays temperature, humidity, wind, pressure, and visibility
- 🔄 Support for Celsius and Fahrenheit
- ⚡ Fast async HTTP requests

## Prerequisites

- [Rust](https://rustup.rs/) installed on your system
- Free API key from [OpenWeatherMap](https://openweathermap.org/api)

## Setup

1. Clone this repository
2. Create a `.env` file in the project root:
   ```
   OPENWEATHER_API_KEY=your_api_key_here
   ```
3. Build and run:
   ```bash
   cargo build --release
   cargo run -- --city "London"
   ```

## Usage

```bash
# Get weather for a city (Celsius)
cargo run -- --city "New York"

# Get weather in Fahrenheit
cargo run -- --city "Tokyo" --unit fahrenheit

# Short form
cargo run -- -c "Paris" -u f
```

## Example Output

```
🌤️  Weather App
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

📍 Fetching weather for: London

┌────────────────────────────────────────┐
│ 📍 London, GB                          │
├────────────────────────────────────────┤
│ ☁️ scattered clouds                    │
├────────────────────────────────────────┤
│ 🌡️  Temperature: 12.5°C                │
│    Feels like:  10.2°C                 │
│    Min: 11.0°C  Max: 14.0°C            │
├────────────────────────────────────────┤
│ 💧 Humidity:    78%                    │
│ 💨 Wind:        4.5 m/s                │
│ 🔽 Pressure:    1015 hPa               │
│ 👁️  Visibility:  10 km                 │
└────────────────────────────────────────┘
```

## Project Structure

```
weather_app/
├── Cargo.toml          # Dependencies and project config
├── .env                # API key (create from .env.example)
├── .env.example        # Template for .env
├── README.md           # This file
└── src/
    ├── main.rs         # Entry point & CLI
    ├── api.rs          # API client
    └── models.rs       # Data structures
```

## Dependencies

- `reqwest` - HTTP client
- `tokio` - Async runtime
- `serde` - Serialization
- `clap` - CLI argument parsing
- `colored` - Terminal colors
- `dotenv` - Environment variables

## License

MIT License - feel free to use this in your portfolio!

---

Built with ❤️ and Rust 🦀
