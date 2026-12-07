<?php

namespace App\Models;

use Database\Factories\VoucherFactory;
use Illuminate\Database\Eloquent\Attributes\Fillable;
use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

#[Fillable(['code', 'normalized_code', 'is_active'])]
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
     * @return array<string, string>
     */
    protected function casts(): array
    {
        return [
            'is_active' => 'boolean',
        ];
    }
}
