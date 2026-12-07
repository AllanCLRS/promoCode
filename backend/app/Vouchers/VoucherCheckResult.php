<?php

namespace App\Vouchers;

use Carbon\CarbonImmutable;

final readonly class VoucherCheckResult
{
    /**
     * @param  list<RuleCheck>  $checks  one per rule of the voucher, in order
     */
    public function __construct(
        public string $code,
        public array $checks,
        public CarbonImmutable $checkedAt,
    ) {}

    /**
     * A voucher is valid when all its rules pass (so a voucher without rules is always valid).
     */
    public function isValid(): bool
    {
        foreach ($this->checks as $check) {
            if (! $check->result->passed) {
                return false;
            }
        }

        return true;
    }
}
