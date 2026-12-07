<?php

namespace App\Vouchers;

/**
 * The result of one rule of a voucher, with the identity of that rule.
 */
final readonly class RuleCheck
{
    public function __construct(
        public string $key,
        public string $label,
        public RuleResult $result,
    ) {}
}
