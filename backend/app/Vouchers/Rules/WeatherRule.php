<?php

namespace App\Vouchers\Rules;

use App\Vouchers\RuleContext;
use App\Vouchers\RuleResult;
use App\Weather\WeatherProvider;
use App\Weather\WeatherUnavailable;
use Illuminate\Support\Facades\Log;

/**
 * Valid when it is sunny and warmer than a threshold at a given place, right now.
 *
 * Configuration: {"latitude": 45.764, "longitude": 4.8357, "city": "Lyon",
 *                 "temperature_above": 25, "sunny_weather_codes": [0, 1]}
 */
final class WeatherRule extends AbstractRule
{
    public function __construct(
        private readonly WeatherProvider $weather,
    ) {}

    public function key(): string
    {
        return 'weather';
    }

    public function label(): string
    {
        return 'Météo';
    }

    protected function configurationRules(): array
    {
        // Strict types: "25" in the configuration is a mistake, not a number.
        return [
            'latitude' => ['required', 'numeric:strict', 'between:-90,90'],
            'longitude' => ['required', 'numeric:strict', 'between:-180,180'],
            'city' => ['required', 'string', 'max:100'],
            'temperature_above' => ['required', 'numeric:strict'],
            // WMO weather interpretation codes, from 0 (clear sky) to 99 (thunderstorm with hail).
            'sunny_weather_codes' => ['required', 'array', 'list', 'min:1'],
            'sunny_weather_codes.*' => ['integer:strict', 'between:0,99', 'distinct'],
        ];
    }

    protected function evaluate(RuleContext $context, array $configuration): RuleResult
    {
        /** @var int|float $latitude */
        $latitude = $configuration['latitude'];
        /** @var int|float $longitude */
        $longitude = $configuration['longitude'];
        /** @var string $city */
        $city = $configuration['city'];
        /** @var int|float $threshold */
        $threshold = $configuration['temperature_above'];
        /** @var list<int> $sunnyCodes */
        $sunnyCodes = $configuration['sunny_weather_codes'];

        try {
            $weather = $this->weather->current($latitude, $longitude);
        } catch (WeatherUnavailable $e) {
            // Fail closed: no discount we cannot justify.
            Log::warning('Weather unavailable for a voucher rule.', ['city' => $city, 'error' => $e->getMessage()]);

            return RuleResult::failed("La météo de {$city} est indisponible pour le moment : réessayez dans quelques minutes.");
        }

        // A clear sky at night is not sunny.
        $sunny = $weather->isDay && in_array($weather->weatherCode, $sunnyCodes, true);
        $warm = $weather->temperature > $threshold;

        $sky = match (true) {
            $sunny => 'sous le soleil',
            ! $weather->isDay => 'de nuit',
            default => 'sans soleil',
        };
        $observed = "À {$city}, il fait {$this->celsius($weather->temperature)} {$sky}";

        return $sunny && $warm
            ? RuleResult::passed("{$observed}.")
            : RuleResult::failed("{$observed} : ce coupon demande du soleil et plus de {$this->celsius($threshold)}.");
    }

    private function celsius(int|float $temperature): string
    {
        return str_replace('.', ',', (string) round($temperature, 1)).' °C';
    }
}
