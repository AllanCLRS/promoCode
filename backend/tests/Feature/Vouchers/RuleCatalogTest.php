<?php

use App\Models\Rule;
use App\Vouchers\Exceptions\InvalidRuleConfiguration;
use App\Vouchers\RuleContext;
use App\Vouchers\RuleResolver;
use App\Vouchers\Rules\AbstractRule;
use App\Vouchers\Rules\EvenDayRule;
use App\Vouchers\Rules\WeatherRule;
use Carbon\CarbonImmutable;
use Tests\Fixtures\Weather\FakeWeatherProvider;

it('only registers classes that resolve to a rule', function () {
    $rules = Rule::all();

    expect($rules)->not->toBeEmpty();

    foreach ($rules as $rule) {
        expect(app(RuleResolver::class)->resolve($rule->class))->toBeInstanceOf(AbstractRule::class);
    }
});

it('registers the even day rule with Paris as its default timezone', function () {
    $rule = Rule::query()->where('class', EvenDayRule::class)->sole();

    expect($rule->data)->toBe(['timezone' => 'Europe/Paris'])
        ->and((new EvenDayRule)->configure($rule->data, null))->toBe(['timezone' => 'Europe/Paris']);
});

it('lets a voucher use the even day rule with its defaults only', function () {
    $rule = Rule::query()->where('class', EvenDayRule::class)->sole();
    $context = new RuleContext(now: CarbonImmutable::parse('2027-01-02 12:00:00', 'UTC'));

    expect((new EvenDayRule)->check($context, $rule->data, null)->passed)->toBeTrue();
});

it('registers the weather rule with only the sunny codes as defaults', function () {
    $rule = Rule::query()->where('class', WeatherRule::class)->sole();

    expect($rule->data)->toBe(['sunny_weather_codes' => [0, 1]]);
});

it('makes each voucher give the place and the threshold of the weather rule', function () {
    $rule = Rule::query()->where('class', WeatherRule::class)->sole();

    (new WeatherRule(FakeWeatherProvider::returning(27.5)))->configure($rule->data, null);
})->throws(InvalidRuleConfiguration::class, 'latitude');

it('lets a voucher use the weather rule with its place and threshold', function () {
    $rule = Rule::query()->where('class', WeatherRule::class)->sole();
    $weatherRule = new WeatherRule(FakeWeatherProvider::returning(27.5));
    $lyon = ['latitude' => 45.764, 'longitude' => 4.8357, 'city' => 'Lyon', 'temperature_above' => 25];
    $context = new RuleContext(now: CarbonImmutable::parse('2027-07-02 14:15:00', 'UTC'));

    expect($weatherRule->configure($rule->data, $lyon))->toBe([...$lyon, 'sunny_weather_codes' => [0, 1]])
        ->and($weatherRule->check($context, $rule->data, $lyon)->passed)->toBeTrue();
});
