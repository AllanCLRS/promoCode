<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Attributes\Table;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Relations\Pivot;

/**
 * A rule applied to a voucher: an instance with its own id and configuration.
 *
 * `configuration` overrides the rule's `data` key by key.
 *
 * @property string $id
 * @property array<string, mixed>|null $configuration
 */
#[Table('voucher_rule')]
class VoucherRule extends Pivot
{
    use HasUuids;

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'configuration' => 'array',
        ];
    }
}
