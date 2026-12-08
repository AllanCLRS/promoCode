<?php

use App\Weather\CachedWeatherProvider;
use App\Weather\WeatherUnavailable;
use Carbon\Carbon;
use Illuminate\Cache\ArrayStore;
use Illuminate\Cache\Repository;
use Tests\Fixtures\Weather\FakeWeatherProvider;

beforeEach(function () {
    Carbon::setTestNow('2027-07-02 14:00:00');
    $this->inner = FakeWeatherProvider::returning(27.4);
    // Serializes like the real stores, and like them refuses to unserialize objects.
    $cache = new Repository(new ArrayStore(serializesValues: true, serializableClasses: false));
    $this->weather = new CachedWeatherProvider($this->inner, $cache, ttlSeconds: 600);
});

afterEach(fn () => Carbon::setTestNow());

it('asks the provider once for the same location within the cache lifetime', function () {
    $first = $this->weather->current(45.764, 4.8357);
    Carbon::setTestNow('2027-07-02 14:09:59');
    $second = $this->weather->current(45.764, 4.8357);

    expect($this->inner->requested)->toHaveCount(1)
        ->and($second)->toEqual($first);
});

it('gives back the same weather from the cache, survives serialization included', function () {
    $this->weather->current(45.764, 4.8357);
    $cached = $this->weather->current(45.764, 4.8357);

    expect($cached->temperature)->toBe(27.4)
        ->and($cached->weatherCode)->toBe(0)
        ->and($cached->isDay)->toBeTrue()
        ->and($cached->observedAt->toIso8601String())->toBe('2027-07-02T14:15:00+00:00');
});

it('asks the provider again once the cache has expired', function () {
    $this->weather->current(45.764, 4.8357);
    Carbon::setTestNow('2027-07-02 14:10:01');
    $this->weather->current(45.764, 4.8357);

    expect($this->inner->requested)->toHaveCount(2);
});

it('caches each location separately', function () {
    $this->weather->current(45.764, 4.8357);
    $this->weather->current(43.2965, 5.3698);

    expect($this->inner->requested)->toBe([[45.764, 4.8357], [43.2965, 5.3698]]);
});

it('treats coordinates closer than ~10 m as the same location', function () {
    $this->weather->current(45.76400, 4.83570);
    $this->weather->current(45.764001, 4.835702);

    expect($this->inner->requested)->toHaveCount(1);
});

it('never caches a failure', function () {
    $this->inner->answer = WeatherUnavailable::because('outage');

    expect(fn () => $this->weather->current(45.764, 4.8357))->toThrow(WeatherUnavailable::class);

    $this->inner->answer = FakeWeatherProvider::returning(27.4)->answer;

    expect($this->weather->current(45.764, 4.8357)->temperature)->toBe(27.4)
        ->and($this->inner->requested)->toHaveCount(2);
});
