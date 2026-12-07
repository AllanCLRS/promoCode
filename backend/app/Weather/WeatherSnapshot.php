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
}
