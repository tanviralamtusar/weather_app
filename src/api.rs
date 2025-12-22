use crate::models::WeatherResponse;
use std::error::Error;

const BASE_URL: &str = "https://api.openweathermap.org/data/2.5/weather";

pub async fn fetch_weather(
    city: &str,
    api_key: &str,
    units: &str,
) -> Result<WeatherResponse, Box<dyn Error>> {
    let url = format!(
        "{}?q={}&appid={}&units={}",
        BASE_URL, city, api_key, units
    );

    let response = reqwest::get(&url).await?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_default();
        
        if status.as_u16() == 404 {
            return Err(format!("City '{}' not found. Please check the spelling.", city).into());
        } else if status.as_u16() == 401 {
            return Err("Invalid API key. Please check your OPENWEATHER_API_KEY.".into());
        }
        
        return Err(format!("API Error ({}): {}", status, error_text).into());
    }

    let weather: WeatherResponse = response.json().await?;
    Ok(weather)
}
