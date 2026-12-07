<?php

use App\Vouchers\Exceptions\InvalidRuleConfiguration;
use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;
use App\Vouchers\Rules\EvenDayRule;
use Carbon\CarbonImmutable;

function evenDayAt(string $utc, string $timezone = 'Europe/Paris'): RuleResult
{
    $context = new RuleContext(now: CarbonImmutable::parse($utc, 'UTC'));

    return (new EvenDayRule)->check($context, ['timezone' => $timezone], null);
}

it('passes on even days and fails on odd days', function (string $utc, bool $passes) {
    expect(evenDayAt($utc)->passed)->toBe($passes);
})->with([
    '2 January' => ['2027-01-02 12:00:00', true],
    '3 January' => ['2027-01-03 12:00:00', false],
    '28 February' => ['2027-02-28 12:00:00', true],
    '31 January' => ['2027-01-31 12:00:00', false],
    '1 February, right after the 31st: two odd days in a row' => ['2027-02-01 12:00:00', false],
]);

it('takes the day in the configured timezone, not in UTC', function () {
    // 23:30 UTC on the 2nd is already 00:30 on the 3rd in Paris (UTC+1 in winter).
    expect(evenDayAt('2027-01-02 23:30:00', 'Europe/Paris')->passed)->toBeFalse()
        ->and(evenDayAt('2027-01-02 23:30:00', 'UTC')->passed)->toBeTrue();
});

it('follows daylight saving time', function () {
    // 22:30 UTC on 2 July is 00:30 on the 3rd in Paris (UTC+2 in summer).
    expect(evenDayAt('2027-07-02 22:30:00')->passed)->toBeFalse();
});

it('tells the customer which day it is', function () {
    expect(evenDayAt('2027-01-02 12:00:00')->message)->toBe('Nous sommes le 2 janvier, un jour pair.')
        ->and(evenDayAt('2027-01-03 12:00:00')->message)
        ->toBe("Nous sommes le 3 janvier : ce coupon n'est valable que les jours pairs.");
});

it('refuses an unknown timezone', function () {
    evenDayAt('2027-01-02 12:00:00', 'Mars/Olympus_Mons');
})->throws(InvalidRuleConfiguration::class, 'timezone');

it('identifies itself for the API', function () {
    $rule = new EvenDayRule;

    expect($rule->key())->toBe('even_day')
        ->and($rule->label())->toBe('Jour pair');
});
