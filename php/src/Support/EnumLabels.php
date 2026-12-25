<?php

declare(strict_types=1);

namespace Halogen\Support;

use BackedEnum;
use Halogen\Eloquent\Column;
use Halogen\HasLabel;
use Halogen\I18n\Words;
use Illuminate\Database\Eloquent\Model;
use UnitEnum;

/** @internal */
final class EnumLabels
{
    /**
     * The labels of the enum that the model casts the column to, by value, or null for a column of no enum.
     *
     * @param  Column<Model, mixed>  $column
     * @return array<string>|null
     */
    public static function ofColumn(Column $column): ?array
    {
        $enum = (new ($column->model()))->getCasts()[$column->name()] ?? null;

        return is_string($enum) && is_a($enum, BackedEnum::class, true) ? self::of($enum::cases()) : null;
    }

    /**
     * @param  array<BackedEnum>  $cases
     * @return array<string>
     */
    public static function of(array $cases): array
    {
        $labels = [];
        foreach ($cases as $case) {
            $labels[$case->value] = self::label($case);
        }

        return $labels;
    }

    public static function label(UnitEnum $case): string
    {
        return $case instanceof HasLabel ? $case->label() : Words::text((new Name($case->name))->label());
    }
}
