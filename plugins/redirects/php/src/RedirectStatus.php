<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** How long a redirect lasts. */
enum RedirectStatus: string implements HasColor, HasLabel
{
    /** Search engines move the old address's ranking to the other one. */
    case Permanent = 'permanent';
    /** The old address comes back, such as a campaign's. */
    case Temporary = 'temporary';

    public function code(): int
    {
        return match ($this) {
            self::Permanent => 301,
            self::Temporary => 302,
        };
    }

    public function label(): string
    {
        return match ($this) {
            self::Permanent => __('Permanent (301)'),
            self::Temporary => __('Temporary (302)'),
        };
    }

    public function color(): Color
    {
        return $this === self::Temporary ? Color::Warning : Color::Gray;
    }
}
