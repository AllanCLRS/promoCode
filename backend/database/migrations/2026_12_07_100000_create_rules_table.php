<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * Catalog of rule types: one row per kind of condition a voucher can require.
 * The behaviour lives in the `handler` class; `default_configuration` holds the
 * values used when a voucher does not override them.
 */
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('rules', function (Blueprint $table) {
            $table->uuid('id')->primary();
            $table->string('class')->unique();
            $table->text('description')->nullable();
            $table->jsonb('data')->default('{}');
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('rules');
    }
};
