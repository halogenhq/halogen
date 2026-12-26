<?php

declare(strict_types=1);

namespace App\Enums;

// #region getting-started/tutorial/products-5
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum ProductStatus: string
{
    case Draft = 'draft';
    case Active = 'active';
    case Archived = 'archived';

    /** @return array<string, Color> The color of its badge, by value. */
    public static function colors(): array
    {
        return [
            self::Draft->value => Color::Gray,
            self::Active->value => Color::Success,
            self::Archived->value => Color::Warning,
        ];
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Draft->value => Icon::Pencil,
            self::Active->value => Icon::CircleCheck,
            self::Archived->value => Icon::Archive,
        ];
    }
}
// #endregion getting-started/tutorial/products-5
