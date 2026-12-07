<?php

namespace App\Models;

use App\Vouchers\CodeNormalizer;
use Database\Factories\VoucherFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Casts\Attribute;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

#[Fillable(['code', 'is_active'])]
class Voucher extends Model
{
    /** @use HasFactory<VoucherFactory> */
    use HasFactory, HasUuids;

    /**
     * Rules the voucher requires, all of which must pass.
     *
     * Ordered by pivot id: UUIDv7 is time-ordered, so this is the order rules were attached in.
     *
     * @return BelongsToMany<Rule, $this, VoucherRule>
     */
    public function rules(): BelongsToMany
    {
        return $this->belongsToMany(Rule::class, VoucherRule::class)
            ->withPivot('id', 'configuration')
            ->withTimestamps()
            ->orderByPivot('id');
    }

    /**
     * Setting the code always derives its lookup key, so the two can never drift apart.
     *
     * @return Attribute<string, string>
     */
    protected function code(): Attribute
    {
        return Attribute::make(
            set: fn (string $value) => [
                'code' => trim($value),
                'normalized_code' => CodeNormalizer::normalize($value),
            ],
        );
    }

    /**
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'is_active' => 'boolean',
        ];
    }
}
