<?php

namespace Tests\Fixtures\Rules;

use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;
use App\Vouchers\Rules\AbstractRule;

/**
 * Test double whose outcome is set by its configuration: {"passes": true|false}.
 */
final class StubRule extends AbstractRule
{
    public ?RuleContext $lastContext = null;

    public function key(): string
    {
        return 'stub';
    }

    public function label(): string
    {
        return 'Stub rule';
    }

    protected function configurationRules(): array
    {
        return [
            'passes' => ['required', 'boolean'],
        ];
    }

    protected function evaluate(RuleContext $context, array $configuration): RuleResult
    {
        $this->lastContext = $context;

        return $configuration['passes']
            ? RuleResult::passed('stub passed')
            : RuleResult::failed('stub failed');
    }
}
