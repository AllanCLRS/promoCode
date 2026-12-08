<?php

use App\Weather\CachedWeatherProvider;
use App\Weather\WeatherProvider;
use App\Weather\WeatherSnapshot;
use App\Weather\WeatherUnavailable;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;

/**
 * @param  array<string, mixed>  $current
 */
function fakeOpenMeteo(array $current = [], int $status = 200): void
{
    Http::fake(['api.open-meteo.com/*' => Http::response([
        'current' => array_replace([
            'time' => '2027-07-02T14:15',
            'interval' => 900,
            'temperature_2m' => 27.4,
            'weather_code' => 0,
            'is_day' => 1,
        ], $current),
    ], $status)]);
}

function lyonWeather(): WeatherSnapshot
{
    return app(WeatherProvider::class)->current(45.764, 4.8357);
}

it('is the weather provider bound in the container, behind a cache', function () {
    fakeOpenMeteo();

    lyonWeather();
    lyonWeather();

    expect(app(WeatherProvider::class))->toBeInstanceOf(CachedWeatherProvider::class);
    Http::assertSentCount(1);
});

it('reads the current weather', function () {
    fakeOpenMeteo();

    $weather = lyonWeather();

    expect($weather->temperature)->toBe(27.4)
        ->and($weather->weatherCode)->toBe(0)
        ->and($weather->isDay)->toBeTrue()
        ->and($weather->observedAt->toIso8601String())->toBe('2027-07-02T14:15:00+00:00');
});

it('accepts a whole-number temperature', function () {
    fakeOpenMeteo(['temperature_2m' => 25]);

    expect(lyonWeather()->temperature)->toBe(25.0);
});

it('reads night time', function () {
    fakeOpenMeteo(['is_day' => 0]);

    expect(lyonWeather()->isDay)->toBeFalse();
});

it('asks for the current temperature, weather code and daylight at the given coordinates', function () {
    fakeOpenMeteo();

    lyonWeather();

    Http::assertSent(fn (Request $request) => str_starts_with($request->url(), 'https://api.open-meteo.com/v1/forecast')
        && $request['latitude'] == 45.764
        && $request['longitude'] == 4.8357
        && $request['current'] === 'temperature_2m,weather_code,is_day');
});

it('reports the weather as unavailable when Open-Meteo fails', function () {
    fakeOpenMeteo(status: 503);

    lyonWeather();
})->throws(WeatherUnavailable::class);

it('reports the weather as unavailable when Open-Meteo cannot be reached', function () {
    Http::fake(['api.open-meteo.com/*' => Http::failedConnection()]);

    lyonWeather();
})->throws(WeatherUnavailable::class);

it('reports the weather as unavailable when the answer is not what we expect', function (array $current) {
    fakeOpenMeteo($current);

    lyonWeather();
})->with([
    'missing temperature' => [['temperature_2m' => null]],
    'temperature as text' => [['temperature_2m' => '27.4']],
    'missing weather code' => [['weather_code' => null]],
    'unexpected daylight flag' => [['is_day' => 'yes']],
])->throws(WeatherUnavailable::class, 'unexpected Open-Meteo response');

it('reports the weather as unavailable when the answer has no current block', function () {
    Http::fake(['api.open-meteo.com/*' => Http::response(['error' => true, 'reason' => 'Invalid coordinates'])]);

    lyonWeather();
})->throws(WeatherUnavailable::class);
