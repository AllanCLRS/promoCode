<?php

use App\Models\Rule;
use App\Models\Voucher;
use App\Vouchers\Exceptions\VoucherNotFound;
use App\Vouchers\RuleCheck;
use App\Vouchers\VoucherChecker;
use Illuminate\Support\Facades\Log;
use Tests\Fixtures\Rules\StubRule;

beforeEach(function () {
    $this->stub = Rule::factory()->create(['class' => StubRule::class]);
    $this->checker = app(VoucherChecker::class);
});

/**
 * @param  list<array<string, mixed>|null>  $configurations  one stub rule per entry
 */
function voucherWithStubs(Rule $stub, array $configurations, array $attributes = []): Voucher
{
    $voucher = Voucher::factory()->create($attributes);

    foreach ($configurations as $configuration) {
        $voucher->rules()->attach($stub, ['configuration' => $configuration]);
    }

    return $voucher;
}

/**
 * @param  list<RuleCheck>  $checks
 * @return list<array{0: string, 1: bool, 2: string}>
 */
function summarize(array $checks): array
{
    return array_map(fn (RuleCheck $check) => [$check->key, $check->result->passed, $check->result->message], $checks);
}

it('accepts a voucher whose rules all pass', function () {
    voucherWithStubs($this->stub, [['passes' => true], ['passes' => true]], ['code' => 'DOUBLE']);

    $result = $this->checker->check('DOUBLE');

    expect($result->isValid())->toBeTrue()
        ->and(summarize($result->checks))->toBe([
            ['stub', true, 'stub passed'],
            ['stub', true, 'stub passed'],
        ]);
});

it('rejects a voucher when one rule fails, and still evaluates every rule', function () {
    voucherWithStubs($this->stub, [['passes' => false], ['passes' => true]], ['code' => 'HALF']);

    $result = $this->checker->check('HALF');

    expect($result->isValid())->toBeFalse()
        ->and(summarize($result->checks))->toBe([
            ['stub', false, 'stub failed'],
            ['stub', true, 'stub passed'],
        ]);
});

it('finds a voucher whatever the case, accents or surrounding spaces', function () {
    voucherWithStubs($this->stub, [['passes' => true]], ['code' => 'FÉCHO']);

    $result = $this->checker->check('  fecho ');

    expect($result->code)->toBe('FÉCHO')
        ->and($result->isValid())->toBeTrue();
});

it('accepts a voucher without rules', function () {
    Voucher::factory()->create(['code' => 'FREE']);

    $result = $this->checker->check('FREE');

    expect($result->isValid())->toBeTrue()
        ->and($result->checks)->toBe([]);
});

it('reports an unknown code as not found', function () {
    $this->checker->check('NOPE');
})->throws(VoucherNotFound::class, 'NOPE');

it('reports an inactive voucher as not found', function () {
    Voucher::factory()->inactive()->create(['code' => 'OLD']);

    $this->checker->check('OLD');
})->throws(VoucherNotFound::class);

it('gives every rule the moment of the check', function () {
    $this->travelTo('2027-01-02 10:30:00');
    $stub = new StubRule;
    app()->instance(StubRule::class, $stub);
    voucherWithStubs($this->stub, [['passes' => true]], ['code' => 'TIMED']);

    $result = $this->checker->check('TIMED');

    expect($stub->lastContext?->now->toDateTimeString())->toBe('2027-01-02 10:30:00')
        ->and($result->checkedAt->toDateTimeString())->toBe('2027-01-02 10:30:00');
});

it('fails closed on a misconfigured rule, keeps checking the others and logs the error', function () {
    Log::spy();
    voucherWithStubs($this->stub, [['passes' => 'maybe'], ['passes' => true]], ['code' => 'BROKEN']);

    $result = $this->checker->check('BROKEN');

    expect($result->isValid())->toBeFalse()
        ->and(summarize($result->checks))->toBe([
            ['stub', false, 'Cette condition ne peut pas être vérifiée pour le moment.'],
            ['stub', true, 'stub passed'],
        ]);
    Log::shouldHaveReceived('error')->once()->withArgs(
        fn (string $message, array $context) => $context['voucher'] === 'BROKEN'
            && $context['rule'] === StubRule::class
            && str_contains($context['error'], 'passes'),
    );
});

it('fails closed on a rule whose class is not a rule', function () {
    Log::spy();
    $voucher = Voucher::factory()->create(['code' => 'GHOST']);
    $voucher->rules()->attach(Rule::factory()->create(['class' => 'App\\Vouchers\\Rules\\GhostRule']));

    $result = $this->checker->check('GHOST');

    expect($result->isValid())->toBeFalse()
        ->and($result->checks[0]->key)->toBe('unavailable')
        ->and($result->checks[0]->result->message)->toBe('Cette condition ne peut pas être vérifiée pour le moment.');
    Log::shouldHaveReceived('error')->once();
});
