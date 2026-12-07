<?php

namespace App\Vouchers\Exceptions;

use Illuminate\Contracts\Support\MessageBag;

/**
 * The effective configuration of a rule (defaults + voucher override) is invalid.
 */
final class InvalidRuleConfiguration extends RuleMisconfiguration
{
    /**
     * @param  class-string  $rule
     */
    public static function fromErrors(string $rule, MessageBag $errors): self
    {
        return new self(sprintf('Invalid configuration for %s: %s', $rule, collect($errors->all())->implode(' ')));
    }
}
