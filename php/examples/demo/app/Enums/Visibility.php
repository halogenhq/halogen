<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum Visibility: string implements HasColor, HasIcon, HasLabel
{
    use Colored;
    use Labelled;

    case Public = 'public';
    case Members = 'members';
    case Private = 'private';

    public function color(): Color
    {
        return match ($this) {
            self::Public => Color::Success,
            self::Members => Color::Info,
            self::Private => Color::Gray,
        };
    }

    public function icon(): Icon
    {
        return match ($this) {
            self::Public => Icon::Globe,
            self::Members => Icon::Users,
            self::Private => Icon::Lock,
        };
    }

    /** @return array<string, Icon> The icons, by value. */
    public static function icons(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $case): Icon => $case->icon(), self::cases()));
    }

    /** @return array<string, string> The descriptions, by value. */
    public static function descriptions(): array
    {
        return [
            self::Public->value => __('Anyone on the website.'),
            self::Members->value => __('Readers who are signed in.'),
            self::Private->value => __('Only the staff.'),
        ];
    }
}
