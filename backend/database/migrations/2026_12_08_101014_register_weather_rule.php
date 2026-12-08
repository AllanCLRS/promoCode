<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Str;

return new class extends Migration
{
    /**
     * Written out rather than WeatherRule::class, so that renaming the class later
     * cannot silently rewrite what this migration did.
     */
    private const string CLASS_NAME = 'App\\Vouchers\\Rules\\WeatherRule';

    public function up(): void
    {
        DB::table('rules')->insertOrIgnore([
            'id' => (string) Str::uuid7(),
            'class' => self::CLASS_NAME,
            'description' => "Valable quand le soleil brille et que la température dépasse un seuil, à l'endroit configuré, au moment de la vérification.",
            // Only the technical default: the place and the threshold are each voucher's business.
            'data' => json_encode(['sunny_weather_codes' => [0, 1]], JSON_THROW_ON_ERROR),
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
