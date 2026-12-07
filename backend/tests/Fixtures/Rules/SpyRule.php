<?php

namespace Tests\Fixtures\Rules;

use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;
use App\Vouchers\Rules\AbstractRule;

/**
 * Test double: passes, and remembers the configuration it was evaluated with.
 */
final class SpyRule extends AbstractRule
{
    /** @var array<string, mixed>|null */
    public ?array $evaluatedWith = null;

    public function key(): string
    {
        return 'spy';
    }

    public function label(): string
    {
        return 'Spy rule';
    }

    protected function configurationRules(): array
    {
        return [
            'threshold' => ['required', 'integer'],
            'codes' => ['required', 'list'],
            'codes.*' => ['integer'],
            'label' => ['sometimes', 'string'],
        ];
    }

    protected function evaluate(RuleContext $context, array $configuration): RuleResult
    {
        $this->evaluatedWith = $configuration;

        return RuleResult::passed('ok');
    }
}
