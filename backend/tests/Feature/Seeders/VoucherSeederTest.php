<?php

use App\Models\Rule;
use App\Models\Voucher;
use App\Vouchers\Rules\EvenDayRule;
use App\Vouchers\Rules\WeatherRule;
use Carbon\CarbonImmutable;
use Database\Seeders\VoucherSeeder;
use Illuminate\Support\Facades\Http;

/**
 * jsonb stores keys in its own order: compare configurations by content.
 *
 * @param  array<string, mixed>|null  $configuration
 * @return array<string, mixed>|null
 */
function sortedKeys(?array $configuration): ?array
{
    if ($configuration !== null) {
        ksort($configuration);
    }

    return $configuration;
}

/**
 * @return array<string, list<array{string, array<string, mixed>|null}>> code => [rule class, voucher configuration]
 */
function seededVouchers(): array
{
    return Voucher::query()->with('rules')->orderBy('normalized_code')->get()
        ->mapWithKeys(fn (Voucher $voucher) => [
            $voucher->code => $voucher->rules->map(fn (Rule $rule) => [$rule->class, sortedKeys($rule->pivot->configuration)])->all(),
        ])
        ->all();
}

it('seeds the three vouchers of the brief', function () {
    $this->seed(VoucherSeeder::class);

    $lyon = ['city' => 'Lyon', 'latitude' => 45.764, 'longitude' => 4.8357, 'temperature_above' => 25];

    expect(seededVouchers())->toBe([
        'FÉCHO' => [[WeatherRule::class, $lyon]],
        'FECHOPAIR' => [[WeatherRule::class, $lyon], [EvenDayRule::class, null]],
        'PAIPAIR' => [[EvenDayRule::class, null]],
    ])
        ->and(Voucher::query()->where('is_active', false)->exists())->toBeFalse();
});

it('can run again, and resets the demo vouchers', function () {
    $this->seed(VoucherSeeder::class);
    $before = seededVouchers();

    $fecho = Voucher::query()->where('normalized_code', 'FECHO')->sole();
    $fecho->update(['is_active' => false]);
    $fecho->rules()->attach(Rule::query()->where('class', EvenDayRule::class)->sole());

    $this->seed(VoucherSeeder::class);

    expect(seededVouchers())->toBe($before)
        ->and(Voucher::query()->count())->toBe(3)
        ->and($fecho->fresh()?->is_active)->toBeTrue();
});

it('is what the database seeder runs', function () {
    $this->seed();

    expect(Voucher::query()->orderBy('normalized_code')->pluck('code')->all())->toBe(['FÉCHO', 'FECHOPAIR', 'PAIPAIR']);
});

it('behaves as the brief says through the API', function (string $utc, float $temperature, int $weatherCode, array $expected) {
    $this->seed(VoucherSeeder::class);
    $this->travelTo(CarbonImmutable::parse($utc, 'UTC'));
    Http::fake(['api.open-meteo.com/*' => Http::response([
        'current' => ['time' => '2027-07-02T12:00', 'temperature_2m' => $temperature, 'weather_code' => $weatherCode, 'is_day' => 1],
    ])]);

    foreach ($expected as $code => $valid) {
        $this->postJson('/api/v1/check-voucher', ['code' => $code])
            ->assertOk()
            ->assertJsonPath('data.valid', $valid);
    }
})->with([
    'even day, sunny, 27 °C' => ['2027-07-02 12:00:00', 27.0, 0, ['FÉCHO' => true, 'PAIPAIR' => true, 'FECHOPAIR' => true]],
    'odd day, sunny, 27 °C' => ['2027-07-03 12:00:00', 27.0, 0, ['FÉCHO' => true, 'PAIPAIR' => false, 'FECHOPAIR' => false]],
    'even day, sunny, 25 °C' => ['2027-07-02 12:00:00', 25.0, 0, ['FÉCHO' => false, 'PAIPAIR' => true, 'FECHOPAIR' => false]],
    'even day, overcast, 27 °C' => ['2027-07-02 12:00:00', 27.0, 3, ['FÉCHO' => false, 'PAIPAIR' => true, 'FECHOPAIR' => false]],
    'odd day, overcast, 18 °C' => ['2027-07-03 12:00:00', 18.0, 3, ['FÉCHO' => false, 'PAIPAIR' => false, 'FECHOPAIR' => false]],
]);
