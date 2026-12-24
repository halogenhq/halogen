<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum Stage: string implements HasColor, HasIcon, HasLabel
{
    use Colored;
    use Labelled;

    case Pitch = 'pitch';
    case Draft = 'draft';
    case InReview = 'in_review';
    case Ready = 'ready';

    public function color(): Color
    {
        return match ($this) {
            self::Pitch => Color::Gray,
            self::Draft => Color::Info,
            self::InReview => Color::Warning,
            self::Ready => Color::Success,
        };
    }

    public function icon(): Icon
    {
        return match ($this) {
            self::Pitch => Icon::Lightbulb,
            self::Draft => Icon::PencilLine,
            self::InReview => Icon::ScanEye,
            self::Ready => Icon::CircleCheck,
        };
    }

    /** @return array<string, Icon> The icons, by value. */
    public static function icons(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $case): Icon => $case->icon(), self::cases()));
    }
}
