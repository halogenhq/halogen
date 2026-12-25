<?php

declare(strict_types=1);

namespace Halogen\Support;

use BackedEnum;
use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\Schema\Color;
use Halogen\Schema\CustomColor;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** @internal */
final class EnumLooks
{
    /**
     * @param  array<BackedEnum>  $cases
     * @return array<Color|CustomColor> By value, of the cases that have one.
     */
    public static function colors(array $cases): array
    {
        $colors = [];
        foreach ($cases as $case) {
            if ($case instanceof HasColor) {
                $colors[$case->value] = $case->color();
            }
        }

        return $colors;
    }

    /**
     * @param  array<BackedEnum>  $cases
     * @return array<Icon|CustomIcon> By value, of the cases that have one.
     */
    public static function icons(array $cases): array
    {
        $icons = [];
        foreach ($cases as $case) {
            if ($case instanceof HasIcon) {
                $icons[$case->value] = $case->icon();
            }
        }

        return $icons;
    }
}
