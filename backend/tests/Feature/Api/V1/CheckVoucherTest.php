<?php

use App\Models\Rule;
use App\Models\Voucher;
use App\Vouchers\Rules\EvenDayRule;
use App\Vouchers\Rules\WeatherRule;
use Carbon\CarbonImmutable;
use Illuminate\Http\JsonResponse;
use Illuminate\Support\Facades\Http;
use Illuminate\Testing\TestResponse;

/**
 * @param  list<array{class-string, array<string, mixed>|null}>  $rules  catalog rule and voucher configuration
 */
function apiVoucher(string $code, array $rules, bool $active = true): Voucher
{
    $voucher = Voucher::factory()->create(['code' => $code, 'is_active' => $active]);

    foreach ($rules as [$class, $configuration]) {
        $voucher->rules()->attach(Rule::query()->where('class', $class)->sole(), ['configuration' => $configuration]);
    }

    return $voucher;
}

/**
 * @return array<string, mixed>
 */
function sunnyLyonAbove25(): array
{
    return ['latitude' => 45.764, 'longitude' => 4.8357, 'city' => 'Lyon', 'temperature_above' => 25];
}

function openMeteoReturns(float $temperature, int $weatherCode = 0, int $isDay = 1): void
{
    Http::fake(['api.open-meteo.com/*' => Http::response([
        'current' => ['time' => '2027-07-02T12:00', 'temperature_2m' => $temperature, 'weather_code' => $weatherCode, 'is_day' => $isDay],
    ])]);
}

/**
 * @return TestResponse<JsonResponse>
 */
function checkVoucher(mixed $code): TestResponse
{
    return test()->postJson('/api/v1/check-voucher', ['code' => $code]);
}

beforeEach(function () {
    // 2 July 2027, 14:00 in Lyon: an even day.
    $this->travelTo(CarbonImmutable::parse('2027-07-02 12:00:00', 'UTC'));

    apiVoucher('FÉCHO', [[WeatherRule::class, sunnyLyonAbove25()]]);
    apiVoucher('PAIPAIR', [[EvenDayRule::class, null]]);
    apiVoucher('FECHOPAIR', [[WeatherRule::class, sunnyLyonAbove25()], [EvenDayRule::class, null]]);
});

it('answers with the verdict of every rule of the voucher', function () {
    openMeteoReturns(27.4);

    checkVoucher('FÉCHO')->assertOk()->assertExactJson([
        'data' => [
            'code' => 'FÉCHO',
            'valid' => true,
            'message' => 'Ce code promo est valable.',
            'rules' => [
                ['key' => 'weather', 'label' => 'Météo', 'passed' => true, 'message' => 'À Lyon, il fait 27,4 °C sous le soleil.'],
            ],
            'checked_at' => '2027-07-02T12:00:00+00:00',
        ],
    ]);
});

it('answers 200 for a voucher that is not valid right now: the check itself succeeded', function () {
    openMeteoReturns(18.0);

    checkVoucher('FÉCHO')->assertOk()
        ->assertJsonPath('data.valid', false)
        ->assertJsonPath('data.message', "Ce code promo n'est pas valable pour le moment.")
        ->assertJsonPath('data.rules.0.passed', false)
        ->assertJsonPath('data.rules.0.message', 'À Lyon, il fait 18 °C sous le soleil : ce coupon demande du soleil et plus de 25 °C.');
});

it('validates PAIPAIR on even days only, without asking for the weather', function (string $utc, bool $valid) {
    Http::fake();
    $this->travelTo(CarbonImmutable::parse($utc, 'UTC'));

    checkVoucher('PAIPAIR')->assertOk()->assertJsonPath('data.valid', $valid);
    Http::assertNothingSent();
})->with([
    '2 July' => ['2027-07-02 12:00:00', true],
    '3 July' => ['2027-07-03 12:00:00', false],
]);

it('validates FECHOPAIR when both conditions are met, with a single weather call', function () {
    openMeteoReturns(27.4);

    $response = checkVoucher('FECHOPAIR')->assertOk()->assertJsonPath('data.valid', true);

    expect($response->json('data.rules.*.key'))->toBe(['weather', 'even_day']);
    Http::assertSentCount(1);
});

it('lists every unmet condition of FECHOPAIR, in order', function () {
    openMeteoReturns(18.0, 3);
    $this->travelTo(CarbonImmutable::parse('2027-07-03 12:00:00', 'UTC'));

    $response = checkVoucher('FECHOPAIR')->assertOk()->assertJsonPath('data.valid', false);

    expect($response->json('data.rules.*.passed'))->toBe([false, false])
        ->and($response->json('data.rules.*.key'))->toBe(['weather', 'even_day']);
});

it('refuses the voucher, without erroring, when the weather is unavailable', function () {
    Http::fake(['api.open-meteo.com/*' => Http::response('', 503)]);

    checkVoucher('FÉCHO')->assertOk()
        ->assertJsonPath('data.valid', false)
        ->assertJsonPath('data.rules.0.message', 'La météo de Lyon est indisponible pour le moment : réessayez dans quelques minutes.');
});

it('finds the voucher however the code is typed, and answers with its real spelling', function (string $typed) {
    openMeteoReturns(27.4);

    checkVoucher($typed)->assertOk()->assertJsonPath('data.code', 'FÉCHO');
})->with(['fécho', 'FECHO', '  Fécho  ']);

it('accepts a voucher without rules', function () {
    apiVoucher('BIENVENUE', []);

    checkVoucher('BIENVENUE')->assertOk()
        ->assertJsonPath('data.valid', true)
        ->assertJsonPath('data.rules', []);
});

it('answers 404 for an unknown code', function () {
    checkVoucher('NOPE')->assertNotFound()->assertExactJson(['message' => 'Ce code promo est inconnu.']);
});

it('answers the same 404 for an inactive voucher, so it does not reveal that it exists', function () {
    apiVoucher('ANCIEN', [], active: false);

    checkVoucher('ANCIEN')->assertNotFound()->assertExactJson(['message' => 'Ce code promo est inconnu.']);
});

it('refuses an invalid code with a message for the customer', function (mixed $code, string $message) {
    checkVoucher($code)->assertUnprocessable()->assertJsonValidationErrors(['code' => $message]);
})->with([
    'missing' => [null, 'Saisissez un code promo.'],
    'empty' => ['', 'Saisissez un code promo.'],
    'blank' => ['   ', 'Saisissez un code promo.'],
    'too long' => [str_repeat('A', 65), 'Ce code promo est trop long.'],
    'a number' => [123, 'Le code promo doit être un texte.'],
    'a list' => [['FECHO'], 'Le code promo doit être un texte.'],
]);

it('limits each client to 30 checks per minute', function () {
    foreach (range(1, 30) as $attempt) {
        checkVoucher('NOPE')->assertNotFound();
    }

    checkVoucher('NOPE')->assertTooManyRequests();

    $this->travel(61)->seconds();
    checkVoucher('NOPE')->assertNotFound();
});

it('only answers POST', function () {
    $this->getJson('/api/v1/check-voucher?code=FECHO')->assertMethodNotAllowed();
});
