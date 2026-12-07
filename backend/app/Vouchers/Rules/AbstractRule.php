<?php

namespace App\Vouchers\Rules;

use App\Vouchers\Exceptions\InvalidRuleConfiguration;
use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;
use Illuminate\Support\Facades\Validator;
use Illuminate\Support\MessageBag;

/**
 * Base class of every voucher rule.
 *
 * Adding a rule = extending this class and registering it in the `rules` table:
 * describe the configuration it accepts, and how it evaluates.
 */
abstract class AbstractRule
{
    /**
     * Stable identifier exposed by the API (e.g. "weather"), independent of the PHP class name.
     */
    abstract public function key(): string;

    /**
     * Human-readable name, shown to the customer.
     */
    abstract public function label(): string;

    /**
     * Laravel validation rules describing the configuration this rule accepts.
     * Top-level keys are the only allowed configuration keys.
     *
     * @return array<string, mixed>
     */
    abstract protected function configurationRules(): array;

    /**
     * @param  array<string, mixed>  $configuration  already merged and validated
     */
    abstract protected function evaluate(RuleContext $context, array $configuration): RuleResult;

    /**
     * Single entry point: a rule can never be evaluated with an unvalidated configuration.
     *
     * @param  array<string, mixed>  $defaults  the rule's `data`
     * @param  array<string, mixed>|null  $override  the voucher's pivot `configuration`
     *
     * @throws InvalidRuleConfiguration
     */
    final public function check(RuleContext $context, array $defaults, ?array $override): RuleResult
    {
        return $this->evaluate($context, $this->configure($defaults, $override));
    }

    /**
     * Strict override: each key given by the voucher replaces the default entirely, lists included.
     *
     * @param  array<string, mixed>  $defaults
     * @param  array<string, mixed>|null  $override
     * @return array<string, mixed>
     *
     * @throws InvalidRuleConfiguration
     */
    final public function configure(array $defaults, ?array $override): array
    {
        $configuration = array_replace($defaults, $override ?? []);
        $rules = $this->configurationRules();

        // Reject unknown keys: a typo ("min_temprature") must fail loudly, not fall back to a default.
        $allowed = array_map(fn (string $key) => explode('.', $key)[0], array_keys($rules));
        $unknown = array_diff(array_keys($configuration), $allowed);

        if ($unknown !== []) {
            throw InvalidRuleConfiguration::fromErrors(static::class, new MessageBag([
                'configuration' => 'Unknown keys: '.implode(', ', $unknown).'.',
            ]));
        }

        $validator = Validator::make($configuration, $rules);

        if ($validator->fails()) {
            throw InvalidRuleConfiguration::fromErrors(static::class, $validator->errors());
        }

        /** @var array<string, mixed> $validated */
        $validated = $validator->validated();

        return $validated;
    }
}
