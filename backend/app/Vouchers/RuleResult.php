<?php

namespace App\Vouchers;

/**
 * Outcome of one rule, with a message meant for the customer.
 */
final readonly class RuleResult
{
    private function __construct(
        public bool $passed,
        public string $message,
    ) {}

    public static function passed(string $message): self
    {
        return new self(true, $message);
    }

    public static function failed(string $message): self
    {
        return new self(false, $message);
    }
}
