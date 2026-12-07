<?php

namespace Database\Factories;

use App\Models\Rule;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/**
 * @extends Factory<Rule>
 */
class RuleFactory extends Factory
{
    /**
     * @return array<string, mixed>
     */
    public function definition(): array
    {
        return [
            'class' => 'App\\Vouchers\\Rules\\'.Str::studly(fake()->unique()->word()).'Rule',
            'description' => fake()->sentence(),
            'data' => [],
        ];
    }
}
