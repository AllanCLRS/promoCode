<?php

use App\Models\Voucher;
use App\Vouchers\Exceptions\InvalidRuleClass;
use App\Vouchers\Exceptions\RuleMisconfiguration;
use App\Vouchers\RuleResolver;
use App\Vouchers\Rules\AbstractRule;
use Tests\Fixtures\Rules\SpyRule;

it('builds the rule named by a rules.class value', function () {
    expect(app(RuleResolver::class)->resolve(SpyRule::class))->toBeInstanceOf(SpyRule::class);
});

it('builds rules through the container, so their dependencies can be injected or swapped', function () {
    $spy = new SpyRule;
    app()->instance(SpyRule::class, $spy);

    expect(app(RuleResolver::class)->resolve(SpyRule::class))->toBe($spy);
});

it('refuses a class that is not a concrete rule', function (string $class) {
    app(RuleResolver::class)->resolve($class);
})->with([
    'unknown class' => 'App\\Vouchers\\Rules\\DoesNotExistRule',
    'class that is not a rule' => Voucher::class,
    'the abstract base rule' => AbstractRule::class,
])->throws(InvalidRuleClass::class);

it('refuses a container binding that does not produce a rule', function () {
    app()->bind(SpyRule::class, fn () => new stdClass);

    app(RuleResolver::class)->resolve(SpyRule::class);
})->throws(InvalidRuleClass::class);

it('reports an invalid class as a rule misconfiguration', function () {
    app(RuleResolver::class)->resolve('Nope');
})->throws(RuleMisconfiguration::class, '[Nope] is not a concrete');
