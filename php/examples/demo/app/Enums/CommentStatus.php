<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

enum CommentStatus: string implements HasColor, HasLabel
{
    use Colored;
    use Labelled;

    case Pending = 'pending';
    case Approved = 'approved';
    case Spam = 'spam';

    public function color(): Color
    {
        return match ($this) {
            self::Pending => Color::Warning,
            self::Approved => Color::Success,
            self::Spam => Color::Danger,
        };
    }
}
