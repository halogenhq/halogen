<?php

declare(strict_types=1);

namespace App\Admin;

use Illuminate\Support\Facades\Lang;

/** The catalogs hold a plural by its categories, as the panel's own do, and Vietnamese has the last alone. */
final class Plural
{
    public static function of(int $count, string $one, string $other): string
    {
        $line = Lang::get($other);
        $line = is_array($line) ? $line['other'] ?? $other : ($count === 1 ? $one : $other);

        return strtr(is_string($line) ? $line : $other, [':count' => (string) $count]);
    }
}
