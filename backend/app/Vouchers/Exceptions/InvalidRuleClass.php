<?php

namespace App\Vouchers\Exceptions;

use App\Vouchers\Rules\AbstractRule;

/**
 * A `rules.class` value does not name a concrete AbstractRule.
 */
final class InvalidRuleClass extends RuleMisconfiguration
{
    public static function for(string $class): self
    {
        return new self(sprintf('[%s] is not a concrete %s.', $class, AbstractRule::class));
    }
}
