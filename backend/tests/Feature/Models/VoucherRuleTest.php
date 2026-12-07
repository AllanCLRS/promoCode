<?php

use App\Models\Rule;
use App\Models\Voucher;
use Illuminate\Database\QueryException;
use Illuminate\Support\Str;

it('identifies vouchers and rules with time-ordered UUIDv7', function () {
    $voucher = Voucher::factory()->create();
    $rule = Rule::factory()->create();

    expect(Str::isUuid($voucher->id, 7))->toBeTrue()
        ->and(Str::isUuid($rule->id, 7))->toBeTrue();
});

it('attaches a rule to a voucher with its own id and configuration', function () {
    $voucher = Voucher::factory()->create();
    $rule = Rule::factory()->create(['data' => ['timezone' => 'Europe/Paris']]);

    $voucher->rules()->attach($rule, ['configuration' => ['min_temperature' => 25]]);

    $attached = $voucher->rules()->sole();

    expect(Str::isUuid($attached->pivot->id, 7))->toBeTrue()
        ->and($attached->pivot->configuration)->toBe(['min_temperature' => 25])
        ->and($attached->data)->toBe(['timezone' => 'Europe/Paris']);
});

it('stores a missing voucher configuration as null', function () {
    $voucher = Voucher::factory()->create();

    $voucher->rules()->attach(Rule::factory()->create());

    expect($voucher->rules()->sole()->pivot->configuration)->toBeNull();
});

it('allows the same rule twice on a voucher, each with its own configuration', function () {
    $voucher = Voucher::factory()->create();
    $weather = Rule::factory()->create();

    $voucher->rules()->attach($weather, ['configuration' => ['city_label' => 'Lyon']]);
    $voucher->rules()->attach($weather, ['configuration' => ['city_label' => 'Paris']]);

    expect($voucher->rules()->get()->pluck('pivot.configuration.city_label')->all())
        ->toBe(['Lyon', 'Paris']);
});

it('returns rules in the order they were attached', function () {
    $voucher = Voucher::factory()->create();
    $rules = Rule::factory()->count(3)->create();

    foreach ($rules->reverse() as $rule) {
        $voucher->rules()->attach($rule);
    }

    expect($voucher->rules()->pluck('rules.id')->all())
        ->toBe($rules->reverse()->pluck('id')->values()->all());
});

it('derives the normalized code from the displayed code', function () {
    $voucher = Voucher::factory()->create(['code' => ' FÉCHO ']);

    expect($voucher->code)->toBe('FÉCHO')
        ->and($voucher->normalized_code)->toBe('FECHO');
});

it('rejects two vouchers whose codes only differ by case or accents', function () {
    Voucher::factory()->create(['code' => 'FÉCHO']);

    Voucher::factory()->create(['code' => 'fecho']);
})->throws(QueryException::class);

it('rejects two rules with the same handler class', function () {
    Rule::factory()->create(['class' => 'App\\Vouchers\\Rules\\EvenDayRule']);

    Rule::factory()->create(['class' => 'App\\Vouchers\\Rules\\EvenDayRule']);
})->throws(QueryException::class);

it('detaches its rules when a voucher is deleted', function () {
    $voucher = Voucher::factory()->create();
    $rule = Rule::factory()->create();
    $voucher->rules()->attach($rule);

    $voucher->delete();

    expect($rule->vouchers()->count())->toBe(0)
        ->and(Rule::find($rule->id))->not->toBeNull();
});

it('refuses to delete a rule still used by a voucher', function () {
    $rule = Rule::factory()->create();
    Voucher::factory()->create()->rules()->attach($rule);

    $rule->delete();
})->throws(QueryException::class);
