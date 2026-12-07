<?php

namespace App\Weather;

use RuntimeException;
use Throwable;

/**
 * The current weather could not be obtained (network error, provider down, unexpected answer).
 */
final class WeatherUnavailable extends RuntimeException
{
    public static function because(string $reason, ?Throwable $previous = null): self
    {
        return new self("Weather unavailable: {$reason}", previous: $previous);
    }
}
