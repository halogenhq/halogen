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
}
