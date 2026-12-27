<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

/** What the stored values of a flag say together, or one of them. */
enum FlagState: string implements HasColor, HasLabel
{
    case On = 'on';
    case Off = 'off';
    /** On for some and off for others. */
    case Mixed = 'mixed';
    /** Nobody has checked the flag, so its rule hasn't run. */
    case Unchecked = 'unchecked';
    /** Values that aren't on or off, such as the name of a variant. */
    case Other = 'other';
    /** The application's store lists no values. */
    case Unknown = 'unknown';

    public static function together(Counts $counts): self
    {
        return match (true) {
            $counts->other > 0 => self::Other,
            $counts->on > 0 && $counts->off > 0 => self::Mixed,
            $counts->on > 0 => self::On,
            $counts->off > 0 => self::Off,
            default => self::Unchecked,
        };
    }

    public function label(): string
    {
        return match ($this) {
            self::On => __('On'),
            self::Off => __('Off'),
            self::Mixed => __('On for some'),
            self::Unchecked => __('Not checked yet'),
            self::Other => __('Other values'),
            self::Unknown => __('Unknown'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::On => Color::Success,
            self::Mixed => Color::Info,
            self::Other => Color::Warning,
            self::Off, self::Unchecked, self::Unknown => Color::Gray,
        };
    }
}
