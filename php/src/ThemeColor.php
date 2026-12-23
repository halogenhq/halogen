<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Appearance\CssColor;
use InvalidArgumentException;

/** The color of the browser's bar around the panel: `ThemeColor::make('#fafaf9')->dark('#10110f')`. */
final class ThemeColor
{
    /** @internal */
    public private(set) string $dark;

    private function __construct(public readonly string $light)
    {
        $this->dark = $light;
    }

    public static function make(string $color): self
    {
        return new self(self::checked($color));
    }

    /** In dark mode. */
    public function dark(string $color): self
    {
        $this->dark = self::checked($color);

        return $this;
    }

    private static function checked(string $color): string
    {
        return CssColor::parse($color) !== null
            ? $color
            : throw new InvalidArgumentException("[{$color}] is no color of a browser's bar: give an opaque one, such as `#fafaf9`.");
    }
}
