<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;
use Illuminate\Support\Str;

/** @phpstan-require-implements HasLabel */
trait Labelled
{
    public function label(): string
    {
        return __(Str::ucfirst(Str::lower(Str::headline($this->name))));
    }

    /** @return array<string, string> The labels, by value. */
    public static function options(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $case): string => $case->label(), self::cases()));
    }
}
