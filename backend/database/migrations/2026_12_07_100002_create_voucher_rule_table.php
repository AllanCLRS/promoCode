<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

/**
 * A rule applied to a voucher. Each row is an instance with its own
 * configuration, which overrides the rule's `data` key by key.
 */
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('voucher_rule', function (Blueprint $table) {
            $table->uuid('id')->primary();
            // Indexed explicitly: PostgreSQL does not index foreign keys, and rules are always loaded per voucher.
            $table->foreignUuid('voucher_id')->index()->constrained()->cascadeOnDelete();
            // A rule type still used by a voucher cannot be deleted.
            $table->foreignUuid('rule_id')->constrained()->restrictOnDelete();
            $table->jsonb('configuration')->nullable();
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('voucher_rule');
    }
};
