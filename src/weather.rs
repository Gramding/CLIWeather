use open_meteo_rs::{forecast::Options, Client};

#[derive(Debug, Default)]
pub struct Weather {}

impl Weather {
    // Changed return type to String
    pub async fn get_temperature(self) -> String {
        let client = Client::new();
        let mut opts = Options::default();

        opts.location = open_meteo_rs::Location {
            lat: 51.1376,
            lng: 9.421,
        };

        opts.temperature_unit = Some(open_meteo_rs::forecast::TemperatureUnit::Celsius);
        opts.current.push("temperature_2m".into());

        // 1. Remove .ok()? and handle the Result explicitly or use unwrap_or_default
        // If the API call fails, we return a default string immediately
        let res = match client.forecast(opts).await {
            Ok(r) => r,
            Err(_) => return "N/A".to_string(),
        };

        // 2. Chain the extraction, providing a default at the very end
        res.current
            .as_ref()
            .and_then(|c| c.values.get("temperature_2m"))
            .and_then(|item| item.value.as_f64())
            .map(|temp| format!("{:.1}°C", temp))
            .unwrap_or_else(|| "N/A".to_string()) // This ensures we always return a String
    }
}

