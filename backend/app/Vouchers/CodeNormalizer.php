<?php

namespace App\Vouchers;

use Illuminate\Support\Str;

/**
 * Turns whatever a customer types into the canonical lookup key of a voucher,
 * so that " fécho", "Fécho" and "FECHO" all designate the same voucher.
 */
final class CodeNormalizer
{
    /**
     * Pure and dependency-free, hence static: there is nothing to inject or swap.
     */
    public static function normalize(string $code): string
    {
        // Str::ascii also handles decomposed accents (e + U+0301) and ligatures (Œ, ß).
        return Str::upper(Str::ascii(trim($code)));
    }
}
