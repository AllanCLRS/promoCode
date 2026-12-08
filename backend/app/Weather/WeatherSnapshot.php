<?php

namespace App\Weather;

use Carbon\CarbonImmutable;

/**
 * Current weather at a location.
 */
final readonly class WeatherSnapshot
{
    /**
     * @param  float  $temperature  in °C
     * @param  int  $weatherCode  WMO weather interpretation code (0 = clear sky, 1 = mainly clear…)
     */
    public function __construct(
        public float $temperature,
        public int $weatherCode,
        public bool $isDay,
        public CarbonImmutable $observedAt,
    ) {}

    /**
     * Plain data, safe to cache: the cache refuses to unserialize objects (cache.serializable_classes).
     *
     * @return array{temperature: float, weather_code: int, is_day: bool, observed_at: string}
     */
    public function toArray(): array
    {
        return [
            'temperature' => $this->temperature,
            'weather_code' => $this->weatherCode,
            'is_day' => $this->isDay,
            'observed_at' => $this->observedAt->toIso8601String(),
        ];
    }

    /**
     * @param  array{temperature: float, weather_code: int, is_day: bool, observed_at: string}  $data
     */
    public static function fromArray(array $data): self
    {
        return new self(
            temperature: $data['temperature'],
            weatherCode: $data['weather_code'],
            isDay: $data['is_day'],
            observedAt: CarbonImmutable::parse($data['observed_at']),
        );
    }
}
