<?php

namespace App\Vouchers\Rules;

use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;

/**
 * Valid on even days of the month (2, 4, 6…), in the configured timezone.
 *
 * Configuration: {"timezone": "Europe/Paris"}
 */
final class EvenDayRule extends AbstractRule
{
    public function key(): string
    {
        return 'even_day';
    }

    public function label(): string
    {
        return 'Jour pair';
    }

    protected function configurationRules(): array
    {
        return [
            'timezone' => ['required', 'string', 'timezone:all'],
        ];
    }

    protected function evaluate(RuleContext $context, array $configuration): RuleResult
    {
        /** @var string $timezone */
        $timezone = $configuration['timezone'];

        // The app runs in UTC: around midnight, the day depends on where the customer is.
        $today = $context->now->setTimezone($timezone);
        $date = $today->settings(['locale' => 'fr'])->translatedFormat('j F');

        return $today->day % 2 === 0
            ? RuleResult::passed("Nous sommes le {$date}, un jour pair.")
            : RuleResult::failed("Nous sommes le {$date} : ce coupon n'est valable que les jours pairs.");
    }
}
