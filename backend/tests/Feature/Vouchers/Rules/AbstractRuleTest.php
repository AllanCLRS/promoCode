<?php

use App\Vouchers\Exceptions\InvalidRuleConfiguration;
use App\Vouchers\RuleContext;
use Carbon\CarbonImmutable;
use Tests\Fixtures\Rules\SpyRule;

beforeEach(function () {
    $this->rule = new SpyRule;
    $this->context = new RuleContext(now: CarbonImmutable::now());
    $this->defaults = ['threshold' => 25, 'codes' => [0, 1]];
});

it('uses the rule defaults when the voucher has no configuration', function () {
    $this->rule->check($this->context, $this->defaults, null);

    expect($this->rule->evaluatedWith)->toBe(['threshold' => 25, 'codes' => [0, 1]]);
});

it('lets the voucher override a default while keeping the others', function () {
    $this->rule->check($this->context, $this->defaults, ['threshold' => 32]);

    expect($this->rule->evaluatedWith)->toBe(['threshold' => 32, 'codes' => [0, 1]]);
});

it('replaces a default list entirely instead of merging it index by index', function () {
    $this->rule->check($this->context, $this->defaults, ['codes' => [0]]);

    expect($this->rule->evaluatedWith['codes'])->toBe([0]);
});

it('accepts a configuration provided by the voucher only', function () {
    $this->rule->check($this->context, [], ['threshold' => 10, 'codes' => [3]]);

    expect($this->rule->evaluatedWith)->toBe(['threshold' => 10, 'codes' => [3]]);
});

it('returns the result of the evaluation', function () {
    $result = $this->rule->check($this->context, $this->defaults, null);

    expect($result->passed)->toBeTrue()
        ->and($result->message)->toBe('ok');
});

it('refuses an invalid configuration without evaluating the rule', function (array $override) {
    expect(fn () => $this->rule->check($this->context, $this->defaults, $override))
        ->toThrow(InvalidRuleConfiguration::class);

    expect($this->rule->evaluatedWith)->toBeNull();
})->with([
    'wrong type' => [['threshold' => 'hot']],
    'wrong list item type' => [['codes' => ['sunny']]],
    'list replaced by a map' => [['codes' => ['a' => 1]]],
]);

it('refuses a configuration missing a required key', function () {
    $this->rule->check($this->context, ['codes' => [0]], null);
})->throws(InvalidRuleConfiguration::class, 'threshold');

it('refuses unknown keys, so a typo cannot silently fall back to a default', function () {
    $this->rule->check($this->context, $this->defaults, ['treshold' => 32]);
})->throws(InvalidRuleConfiguration::class, 'Unknown keys: treshold.');

it('names the misconfigured rule in the error', function () {
    $this->rule->check($this->context, [], null);
})->throws(InvalidRuleConfiguration::class, SpyRule::class);
