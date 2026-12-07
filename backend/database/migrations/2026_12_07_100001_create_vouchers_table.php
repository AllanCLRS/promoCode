<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('vouchers', function (Blueprint $table) {
            $table->uuid('id')->primary();
            // As displayed to customers, accents included (e.g. "FÉCHO").
            $table->string('code');
            // Lookup key, uppercased and accent-free (e.g. "FECHO"), so "fécho" and "FECHO" match.
            $table->string('normalized_code')->unique();
            $table->boolean('is_active')->default(true);
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('vouchers');
    }
};
