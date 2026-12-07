<?php

namespace App\Providers;

use App\Weather\OpenMeteoWeatherProvider;
use App\Weather\WeatherProvider;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory as Http;
use Illuminate\Support\Facades\Config;
use Illuminate\Support\ServiceProvider;

final class WeatherServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->bind(WeatherProvider::class, fn (Application $app) => new OpenMeteoWeatherProvider(
            $app->make(Http::class),
            Config::string('services.open_meteo.url'),
            Config::integer('services.open_meteo.timeout'),
        ));
    }
}
