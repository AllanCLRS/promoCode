<?php

namespace App\Models;

use Database\Factories\RuleFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/**
 * A rule type of the catalog, one per handler `class`.
 *
 * `data` only holds technical defaults, each key of which a voucher may override.
 *
 * @property string $class
 * @property array<string, mixed> $data
 * @property-read VoucherRule $pivot set when loaded through a voucher
 */
#[Fillable(['class', 'description', 'data'])]
class Rule extends Model
{
    /** @use HasFactory<RuleFactory> */
    use HasFactory, HasUuids;

    /**
     * @return BelongsToMany<Voucher, $this, VoucherRule>
     */
    public function vouchers(): BelongsToMany
    {
        return $this->belongsToMany(Voucher::class, VoucherRule::class)
            ->withPivot('id', 'configuration')
            ->withTimestamps();
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'data' => 'array',
        ];
    }
}
