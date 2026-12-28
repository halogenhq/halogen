<?php

declare(strict_types=1);

namespace App\Enums;

// #region getting-started/tutorial/products-5
use Halogen\HasColor;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum ProductStatus: string implements HasColor
{
    case Draft = 'draft';
    case Active = 'active';
    case Archived = 'archived';

    public function color(): Color
    {
        return match ($this) {
            self::Draft => Color::Gray,
            self::Active => Color::Success,
            self::Archived => Color::Warning,
        };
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
