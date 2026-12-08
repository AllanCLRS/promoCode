<?php

namespace Database\Seeders;

use App\Models\Rule;
use App\Models\Voucher;
use App\Vouchers\CodeNormalizer;
use App\Vouchers\Rules\EvenDayRule;
use App\Vouchers\Rules\WeatherRule;
use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\DB;

/**
 * The three vouchers of the brief. Rules come from the catalog (migrations);
 * each voucher brings its business values in the pivot configuration.
 */
final class VoucherSeeder extends Seeder
{
    /** Sunny and above 25 °C in Lyon. */
    private const array LYON_ABOVE_25 = [
        'latitude' => 45.764,
        'longitude' => 4.8357,
        'city' => 'Lyon',
        'temperature_above' => 25,
    ];

    public function run(): void
    {
        $weather = Rule::query()->where('class', WeatherRule::class)->sole();
        $evenDay = Rule::query()->where('class', EvenDayRule::class)->sole();

        DB::transaction(function () use ($weather, $evenDay) {
            $this->voucher('FÉCHO', [[$weather, self::LYON_ABOVE_25]]);
            $this->voucher('PAIPAIR', [[$evenDay, null]]);
            $this->voucher('FECHOPAIR', [[$weather, self::LYON_ABOVE_25], [$evenDay, null]]);
        });
    }

    /**
     * Idempotent: seeding again resets the voucher to this definition.
     *
     * @param  list<array{Rule, array<string, mixed>|null}>  $rules  in evaluation order, with their configuration
     */
    private function voucher(string $code, array $rules): void
    {
        $voucher = Voucher::query()->where('normalized_code', CodeNormalizer::normalize($code))->first() ?? new Voucher;
        $voucher->fill(['code' => $code, 'is_active' => true])->save();

        $voucher->rules()->detach();

        foreach ($rules as [$rule, $configuration]) {
            $voucher->rules()->attach($rule, ['configuration' => $configuration]);
        }
    }
}
