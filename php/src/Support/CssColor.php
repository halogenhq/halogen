<?php

declare(strict_types=1);

namespace Halogen\Support;

use Halogen\Schema\ColorFormat;

/** @internal */
final class CssColor
{
    private const string NUMBER = '[+-]?(?:\d+(?:\.\d+)?|\.\d+)';

    private const string HUE = '[+-]?(?:\d+(?:\.\d+)?|\.\d+)(?:deg|grad|rad|turn)?';

    /** Whether the text is one color in the notation, and nothing more that a style would read. */
    public static function isValid(string $color, ColorFormat $format): bool
    {
        $number = self::NUMBER;
        $hue = self::HUE;
        $patterns = match ($format) {
            ColorFormat::Hex => ['#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})'],
            ColorFormat::Rgb => self::functions('rgba?', ["{$number}%", "{$number}%", "{$number}%"], ["{$number}", "{$number}", "{$number}"]),
            ColorFormat::Hsl => self::functions('hsla?', [$hue, "{$number}%", "{$number}%"]),
            ColorFormat::Oklch => [self::spaced('oklch', ["{$number}%?", "{$number}%?", $hue])],
        };

        return strlen($color) <= 100 && preg_match('/^(?:'.implode('|', $patterns).')$/iD', $color) === 1;
    }

    /**
     * @param  list<string>  ...$channels
     * @return list<string> The notation with commas and the one with spaces.
     */
    private static function functions(string $name, array ...$channels): array
    {
        $alpha = self::NUMBER.'%?';

        return array_merge(...array_map(fn (array $parts): array => [
            "{$name}\\(\\s*".implode('\s*,\s*', $parts)."(?:\\s*,\\s*{$alpha})?\\s*\\)",
            self::spaced($name, $parts),
        ], array_values($channels)));
    }

    /** @param list<string> $channels */
    private static function spaced(string $name, array $channels): string
    {
        return "{$name}\\(\\s*".implode('\s+', $channels).'(?:\s*\/\s*'.self::NUMBER.'%?)?\s*\)';
    }
}
