<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** Which text of a language goes out. */
enum TextState: string implements HasColor, HasLabel
{
    /** The language has no text of its own, so the next one goes out, in the end the code's. */
    case Default = 'default';
    /** The team's. */
    case Changed = 'changed';
    /** The default, since the team's text names a tag that is gone, or lacks one that the email needs. */
    case NeedsAttention = 'needs_attention';

    public function label(): string
    {
        return match ($this) {
            self::Default => __('Default'),
            self::Changed => __('Changed'),
            self::NeedsAttention => __('Needs attention'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Default => Color::Gray,
            self::Changed => Color::Info,
            self::NeedsAttention => Color::Danger,
        };
    }
}
