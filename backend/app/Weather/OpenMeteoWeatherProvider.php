<?php

namespace App\Weather;

use Carbon\CarbonImmutable;
use Illuminate\Http\Client\ConnectionException;
use Illuminate\Http\Client\Factory as Http;
use Illuminate\Http\Client\RequestException;

/**
 * Current weather from Open-Meteo: free, no API key.
 *
 * @see https://open-meteo.com/en/docs
 */
final readonly class OpenMeteoWeatherProvider implements WeatherProvider
{
    public function __construct(
        private Http $http,
        private string $url,
        private int $timeoutSeconds,
    ) {}

    public function current(float $latitude, float $longitude): WeatherSnapshot
    {
        try {
            $response = $this->http
                ->timeout($this->timeoutSeconds)
                ->get($this->url, [
                    'latitude' => $latitude,
                    'longitude' => $longitude,
                    'current' => 'temperature_2m,weather_code,is_day',
                ])
                ->throw();
        } catch (ConnectionException|RequestException $e) {
            throw WeatherUnavailable::because($e->getMessage(), $e);
        }

        $current = $response->json('current');
        $temperature = is_array($current) ? ($current['temperature_2m'] ?? null) : null;
        $weatherCode = is_array($current) ? ($current['weather_code'] ?? null) : null;
        $isDay = is_array($current) ? ($current['is_day'] ?? null) : null;
        $time = is_array($current) ? ($current['time'] ?? null) : null;

        // Never trust a third-party payload: a missing or mistyped field means no reliable weather.
        if (! (is_int($temperature) || is_float($temperature))
            || ! is_int($weatherCode)
            || ! in_array($isDay, [0, 1], true)
            || ! is_string($time)) {
            throw WeatherUnavailable::because('unexpected Open-Meteo response.');
        }

        return new WeatherSnapshot(
            temperature: (float) $temperature,
            weatherCode: $weatherCode,
            isDay: $isDay === 1,
            // Without a timezone parameter, Open-Meteo answers in GMT.
            observedAt: CarbonImmutable::parse($time, 'UTC'),
        );
    }
}
