<?php

use App\Models\Rule;
use App\Vouchers\RuleContext;
use App\Vouchers\RuleResolver;
use App\Vouchers\Rules\AbstractRule;
use App\Vouchers\Rules\EvenDayRule;
use Carbon\CarbonImmutable;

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
