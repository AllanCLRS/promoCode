<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;

/**
 * Rule types are reference data, needed in every environment: they ship as migrations,
 * alongside their class. Vouchers are not, and live in seeders.
 */
return new class extends Migration
{
    /**
     * Written out rather than EvenDayRule::class, so that renaming the class later
     * cannot silently rewrite what this migration did.
     */
    private const string CLASS_NAME = 'App\\Vouchers\\Rules\\EvenDayRule';

    public function up(): void
    {
        DB::table('rules')->insertOrIgnore([
            'id' => (string) Str::uuid7(),
            'class' => self::CLASS_NAME,
            'description' => 'Valable les jours pairs du mois (2, 4, 6…), dans le fuseau horaire configuré.',
            'data' => json_encode(['timezone' => 'Europe/Paris'], JSON_THROW_ON_ERROR),
            'created_at' => now(),
            'updated_at' => now(),
        ]);
    }

    public function down(): void
    {
        // Fails while a voucher still uses the rule (restrictOnDelete), which is the point.
        DB::table('rules')->where('class', self::CLASS_NAME)->delete();
    }
};
