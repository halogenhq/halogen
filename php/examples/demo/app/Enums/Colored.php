<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasColor;
use Halogen\Schema\Color;

/** @phpstan-require-implements HasColor */
trait Colored
{
    /** @return array<string, Color> The colors, by value. */
    public static function colors(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $case): Color => $case->color(), self::cases()));
    }
}
