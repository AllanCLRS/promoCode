<?php

namespace App\Vouchers\Exceptions;

use RuntimeException;

/**
 * No active voucher matches the typed code. Inactive vouchers are reported the
 * same way, so the API does not reveal that they exist.
 */
final class VoucherNotFound extends RuntimeException
{
    public static function forCode(string $code): self
    {
        return new self(sprintf('No active voucher matches [%s].', $code));
    }
}
