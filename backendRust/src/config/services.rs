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
}
