<?php

namespace App\Weather;

/**
 * Source of current weather, so rules never depend on a specific API.
 */
interface WeatherProvider
{
    /**
     * @throws WeatherUnavailable
     */
    public function current(float $latitude, float $longitude): WeatherSnapshot;
}
