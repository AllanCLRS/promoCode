<?php

namespace App\Vouchers\Exceptions;

use Illuminate\Contracts\Support\MessageBag;
use RuntimeException;

/**
 * The effective configuration of a rule (defaults + voucher override) is invalid:
 * a data error, not something the customer did.
 */
final class InvalidRuleConfiguration extends RuntimeException
{
    /**
     * @param  class-string  $rule
     */
    public static function fromErrors(string $rule, MessageBag $errors): self
    {
        return new self(sprintf('Invalid configuration for %s: %s', $rule, collect($errors->all())->implode(' ')));
    }
}
