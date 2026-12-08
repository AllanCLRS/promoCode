<?php

namespace Tests\Fixtures\Weather;

use App\Weather\WeatherProvider;
use App\Weather\WeatherSnapshot;
use App\Weather\WeatherUnavailable;
use Carbon\CarbonImmutable;

/**
 * Test double: answers with a given snapshot (or failure), and counts the calls it receives.
 */
final class FakeWeatherProvider implements WeatherProvider
{
    /** @var list<array{float, float}> */
    public array $requested = [];

    public function __construct(
        public WeatherSnapshot|WeatherUnavailable $answer,
    ) {}

    public static function returning(float $temperature, int $weatherCode = 0, bool $isDay = true): self
    {
        return new self(new WeatherSnapshot($temperature, $weatherCode, $isDay, CarbonImmutable::parse('2027-07-02 14:15:00', 'UTC')));
    }

    public static function unavailable(): self
    {
        return new self(WeatherUnavailable::because('fake outage'));
    }

    public function current(float $latitude, float $longitude): WeatherSnapshot
    {
        $this->requested[] = [$latitude, $longitude];

        if ($this->answer instanceof WeatherUnavailable) {
            throw $this->answer;
        }

        return $this->answer;
    }
}
