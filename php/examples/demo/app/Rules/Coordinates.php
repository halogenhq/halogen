<?php

declare(strict_types=1);

namespace App\Rules;

use Closure;
use Illuminate\Contracts\Validation\ValidationRule;

/** A place on the map, as `{"lat": 21.02, "lng": 105.85}`. */
final class Coordinates implements ValidationRule
{
    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        $isWithin = fn (mixed $degrees, int $bound): bool => (is_int($degrees) || is_float($degrees)) && abs($degrees) <= $bound;
        if (! is_array($value) || count($value) !== 2 || ! $isWithin($value['lat'] ?? null, 90) || ! $isWithin($value['lng'] ?? null, 180)) {
            $fail('validation.in')->translate();
        }
    }
}
