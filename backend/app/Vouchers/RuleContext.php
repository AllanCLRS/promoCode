<?php

namespace App\Vouchers;

use Carbon\CarbonImmutable;

/**
 * Everything a rule may need to know about the current check, built once per request.
 *
 * Grows with future rules (cart, customer…) without changing any rule signature.
 */
final readonly class RuleContext
{
    public function __construct(
        public CarbonImmutable $now,
    ) {}
}
