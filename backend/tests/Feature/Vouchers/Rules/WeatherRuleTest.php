<?php

use App\Vouchers\Exceptions\InvalidRuleConfiguration;
use App\Vouchers\RuleContext;
use App\Vouchers\RuleResolver;
use App\Vouchers\RuleResult;
use App\Vouchers\Rules\WeatherRule;
use App\Weather\WeatherProvider;
use Carbon\CarbonImmutable;
use Illuminate\Support\Facades\Log;
use Tests\Fixtures\Weather\FakeWeatherProvider;

/**
 * FÉCHO's configuration: the rule's default sunny codes, Lyon and 25 °C on the voucher.
 *
 * @param  array<string, mixed>  $override
 */
function weatherCheck(FakeWeatherProvider $weather, array $override = []): RuleResult
{
    $context = new RuleContext(now: CarbonImmutable::parse('2027-07-02 14:15:00', 'UTC'));

    return (new WeatherRule($weather))->check(
        $context,
        ['sunny_weather_codes' => [0, 1]],
        [...['latitude' => 45.764, 'longitude' => 4.8357, 'city' => 'Lyon', 'temperature_above' => 25], ...$override],
    );
}

it('passes when it is sunny and warm enough', function (int $weatherCode) {
    expect(weatherCheck(FakeWeatherProvider::returning(27.5, $weatherCode))->passed)->toBeTrue();
})->with([
    'clear sky' => 0,
    'mainly clear' => 1,
]);

it('fails without sun, however warm it is', function (int $weatherCode) {
    expect(weatherCheck(FakeWeatherProvider::returning(32.0, $weatherCode))->passed)->toBeFalse();
})->with([
    'partly cloudy' => 2,
    'overcast' => 3,
    'rain' => 61,
    'thunderstorm' => 95,
]);

it('fails at night, even under a clear sky', function () {
    expect(weatherCheck(FakeWeatherProvider::returning(27.5, 0, isDay: false))->passed)->toBeFalse();
});

it('requires a temperature strictly above the threshold', function (float $temperature, bool $passes) {
    expect(weatherCheck(FakeWeatherProvider::returning($temperature))->passed)->toBe($passes);
})->with([
    'exactly 25 °C' => [25.0, false],
    '25.1 °C' => [25.1, true],
    'sunny but cold' => [12.0, false],
]);

it('asks for the weather at the configured place', function () {
    $weather = FakeWeatherProvider::returning(27.5);

    weatherCheck($weather);

    expect($weather->requested)->toBe([[45.764, 4.8357]]);
});

it('tells the customer what the weather is', function (FakeWeatherProvider $weather, string $message) {
    expect(weatherCheck($weather)->message)->toBe($message);
})->with([
    'sunny and warm' => [fn () => FakeWeatherProvider::returning(27.46), 'À Lyon, il fait 27,5 °C sous le soleil.'],
    'too cold' => [fn () => FakeWeatherProvider::returning(18.0), 'À Lyon, il fait 18 °C sous le soleil : ce coupon demande du soleil et plus de 25 °C.'],
    'no sun' => [fn () => FakeWeatherProvider::returning(27.5, 3), 'À Lyon, il fait 27,5 °C sans soleil : ce coupon demande du soleil et plus de 25 °C.'],
    'night' => [fn () => FakeWeatherProvider::returning(26.0, 0, isDay: false), 'À Lyon, il fait 26 °C de nuit : ce coupon demande du soleil et plus de 25 °C.'],
    'negative' => [fn () => FakeWeatherProvider::returning(-2.3, 71), 'À Lyon, il fait -2,3 °C sans soleil : ce coupon demande du soleil et plus de 25 °C.'],
]);

it('fails closed when the weather is unavailable', function () {
    Log::spy();

    $result = weatherCheck(FakeWeatherProvider::unavailable());

    expect($result->passed)->toBeFalse()
        ->and($result->message)->toBe('La météo de Lyon est indisponible pour le moment : réessayez dans quelques minutes.');

    Log::shouldHaveReceived('warning')->once()->withArgs(
        fn (string $message, array $context) => $context['city'] === 'Lyon' && str_contains($context['error'], 'fake outage'),
    );
});

it('lets a voucher replace the sunny codes entirely', function () {
    $partlyCloudy = FakeWeatherProvider::returning(27.5, 2);

    expect(weatherCheck($partlyCloudy, ['sunny_weather_codes' => [0, 1, 2]])->passed)->toBeTrue()
        ->and(weatherCheck($partlyCloudy, ['sunny_weather_codes' => [2]])->passed)->toBeTrue()
        ->and(weatherCheck(FakeWeatherProvider::returning(27.5, 0), ['sunny_weather_codes' => [2]])->passed)->toBeFalse();
});

it('refuses an invalid configuration before asking for the weather', function (array $override, string $error) {
    $weather = FakeWeatherProvider::returning(27.5);

    expect(fn () => weatherCheck($weather, $override))->toThrow(InvalidRuleConfiguration::class, $error)
        ->and($weather->requested)->toBe([]);
})->with([
    'latitude out of range' => [['latitude' => 91], 'latitude'],
    'longitude out of range' => [['longitude' => -181], 'longitude'],
    'temperature as a string' => [['temperature_above' => '25'], 'temperature above'],
    'no city' => [['city' => ''], 'city'],
    'no sunny code' => [['sunny_weather_codes' => []], 'sunny weather codes'],
    'sunny codes as a map' => [['sunny_weather_codes' => ['clear' => 0]], 'sunny weather codes'],
    'unknown weather code' => [['sunny_weather_codes' => [0, 150]], 'sunny_weather_codes.1'],
    'weather code as a string' => [['sunny_weather_codes' => ['0']], 'sunny_weather_codes.0'],
    'duplicate weather code' => [['sunny_weather_codes' => [0, 0]], 'sunny_weather_codes.0'],
    'typo in a key' => [['temprature_above' => 25], 'temprature_above'],
]);

it('requires the place and the threshold, which have no default', function () {
    (new WeatherRule(FakeWeatherProvider::returning(27.5)))->configure(['sunny_weather_codes' => [0, 1]], null);
})->throws(InvalidRuleConfiguration::class, 'latitude');

it('gets its weather provider from the container', function () {
    $weather = FakeWeatherProvider::returning(27.5);
    app()->instance(WeatherProvider::class, $weather);

    $rule = app(RuleResolver::class)->resolve(WeatherRule::class);
    $rule->check(
        new RuleContext(now: CarbonImmutable::now()),
        ['sunny_weather_codes' => [0, 1]],
        ['latitude' => 45.764, 'longitude' => 4.8357, 'city' => 'Lyon', 'temperature_above' => 25],
    );

    expect($weather->requested)->toHaveCount(1);
});

it('identifies itself for the API', function () {
    $rule = new WeatherRule(FakeWeatherProvider::returning(27.5));

    expect($rule->key())->toBe('weather')
        ->and($rule->label())->toBe('Météo');
});
