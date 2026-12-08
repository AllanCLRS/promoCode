<?php

namespace App\Weather;

use Illuminate\Contracts\Cache\Repository as Cache;

/**
 * Decorator: remembers the weather of a location for a while, so that checks made
 * close together (FÉCHO then FECHOPAIR, a customer retrying…) call the provider once.
 * Failures are never cached.
 */
final readonly class CachedWeatherProvider implements WeatherProvider
{
    public function __construct(
        private WeatherProvider $inner,
        private Cache $cache,
        private int $ttlSeconds,
    ) {}

    public function current(float $latitude, float $longitude): WeatherSnapshot
    {
        // Rounded to ~10 m, so the same place always hits the same entry.
        $key = sprintf('weather:%.4f,%.4f', $latitude, $longitude);

        /** @var array{temperature: float, weather_code: int, is_day: bool, observed_at: string} $cached */
        $cached = $this->cache->remember(
            $key,
            $this->ttlSeconds,
            fn () => $this->inner->current($latitude, $longitude)->toArray(),
        );

        return WeatherSnapshot::fromArray($cached);
    }
}
