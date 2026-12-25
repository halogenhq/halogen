<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum MeetupKind: string implements HasColor, HasIcon, HasLabel
{
    use Colored;
    use Labelled;

    case Talk = 'talk';
    case Workshop = 'workshop';
    case Social = 'social';

    public function color(): Color
    {
        return match ($this) {
            self::Talk => Color::Primary,
            self::Workshop => Color::Warning,
            self::Social => Color::Success,
        };
    }

    public function icon(): Icon
    {
        return match ($this) {
            self::Talk => Icon::Presentation,
            self::Workshop => Icon::Hammer,
            self::Social => Icon::Coffee,
        };
    }

    /** @return array<string, Icon> The icons, by value. */
    public static function icons(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $case): Icon => $case->icon(), self::cases()));
    }
}
