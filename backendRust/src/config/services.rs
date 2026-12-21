use laravel::config::Section;
use laravel::time::ExactDuration;

/// Open-Meteo, the weather API behind the weather rule: free, no API key.
#[derive(Clone, Section)]
pub struct OpenMeteo {
    /// The forecast endpoint.
    #[env("OPEN_METEO_URL", default = "https://api.open-meteo.com/v1/forecast")]
    pub url: String,

    /// How long to wait for an answer. Keep it short: the customer is waiting for the check.
    #[env("OPEN_METEO_TIMEOUT", seconds, default = 3)]
    pub timeout: ExactDuration,

    /// How long to keep the weather of a location. Open-Meteo refreshes current conditions every 15 minutes.
    #[env("OPEN_METEO_CACHE_TTL", seconds, default = 600)]
    pub cache_ttl: ExactDuration,
}
