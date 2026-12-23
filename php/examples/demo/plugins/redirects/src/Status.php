<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** What the website answers an old link with. */
enum Status: string implements HasColor, HasLabel
{
    case MovedPermanently = 'moved_permanently';
    // As 301, and a form that was posted to the old link is posted again.
    case PermanentRedirect = 'permanent_redirect';
    // The old link comes back, such as a campaign's.
    case Found = 'found';

    public function code(): int
    {
        return match ($this) {
            self::MovedPermanently => 301,
            self::PermanentRedirect => 308,
            self::Found => 302,
        };
    }

    public function label(): string
    {
        return match ($this) {
            self::MovedPermanently => __('301 Moved Permanently'),
            self::PermanentRedirect => __('308 Permanent Redirect'),
            self::Found => __('302 Found'),
        };
    }

    public function color(): Color
    {
        return $this === self::Found ? Color::Warning : Color::Gray;
    }
}
