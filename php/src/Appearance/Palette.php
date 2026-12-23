<?php

declare(strict_types=1);

namespace Halogen\Appearance;

/**
 * The shades that the panel's tokens need of one color, in light and dark mode. Each keeps the color's hue, starts at the
 * lightness of the panel's own shade, and moves until WCAG's contrast holds on the panel's surfaces.
 *
 * @phpstan-type Rgb array{int, int, int}
 * @phpstan-type Mode array{surfaces: list<Rgb>, isDark: bool, solid: array{float, float, float}, solidChroma: float, tint: float, text: array{float, float}, ring: array{float, float}, chart: array{float, float}}
 *
 * @internal
 */
final readonly class Palette
{
    private const array WHITE = [255, 255, 255];

    // The near-black text that a light solid takes instead of white.
    private const array DARK_TEXT = [0x17, 0x17, 0x17];

    // The background, muted, card and sidebar of core's `css/tokens.css`. A `tint` is how opaque a color draws under its
    // own text. A solid shifts the color's lightness, and stays between two.
    private const array LIGHT = [
        'surfaces' => [self::WHITE, [0xF5, 0xF5, 0xF5], self::WHITE, [0xFA, 0xFA, 0xFA]],
        'isDark' => false,
        'solid' => [0.0, 0.45, 0.8],
        'solidChroma' => 1.0,
        'tint' => 0.1,
        'text' => [0.5, 0.2],
        'ring' => [0.55, 0.19],
        'chart' => [0.53, 0.19],
    ];

    private const array DARK = [
        'surfaces' => [[0x0A, 0x0A, 0x0A], [0x26, 0x26, 0x26], [0x17, 0x17, 0x17], [0x17, 0x17, 0x17]],
        'isDark' => true,
        'solid' => [0.06, 0.5, 0.85],
        'solidChroma' => 0.85,
        'tint' => 0.2,
        'text' => [0.78, 0.14],
        'ring' => [0.7, 0.15],
        'chart' => [0.66, 0.17],
    ];

    /**
     * @param  array<string, string>  $light  In hex: the solid with its `foreground`, the `text` with what sits `onText`, the `ring` and the `chart`.
     * @param  array<string, string>  $dark
     */
    private function __construct(public array $light, public array $dark) {}

    /** Null where the text is no opaque CSS color. */
    public static function of(string $color): ?self
    {
        $brand = CssColor::parse($color);

        return $brand === null ? null : new self(self::shades($brand, self::LIGHT), self::shades($brand, self::DARK));
    }

    /** @return list<string> The color's tokens, as CSS declarations that hold nothing but hex. */
    public function declarations(string $name, bool $isDark): array
    {
        $shades = $isDark ? $this->dark : $this->light;

        // The components draw the text of the others in the color itself, so they take the one shade that reads.
        return match ($name) {
            'gray' => ["--gray:{$shades['text']}"],
            'danger' => ["--destructive:{$shades['text']}"],
            'success', 'warning', 'info' => ["--{$name}:{$shades['text']}", "--{$name}-foreground:{$shades['onText']}"],
            default => [
                "--{$name}:{$shades['solid']}",
                "--{$name}-foreground:{$shades['foreground']}",
                "--{$name}-text:{$shades['text']}",
                ...($name === 'primary' ? ["--ring:{$shades['ring']}", "--chart-1:{$shades['chart']}"] : []),
            ],
        };
    }

    /**
     * @param  Mode  $mode
     * @return array<string, string>
     */
    private static function shades(CssColor $brand, array $mode): array
    {
        $at = fn (float $lightness, float $chroma): CssColor => new CssColor($lightness, $chroma, $brand->hue);
        [$shift, $least, $most] = $mode['solid'];
        $chroma = $brand->chroma * $mode['solidChroma'];
        $start = $at(min(max($brand->lightness + $shift, $least), $most), $chroma);
        $foreground = self::textOn($start->toRgb());
        $solid = self::fit($start, $foreground !== self::WHITE, [$foreground], 4.5);
        $behind = [...$mode['surfaces'], ...array_map(fn (array $surface): array => self::over($solid, $surface, $mode['tint']), $mode['surfaces'])];
        $shade = fn (float $lightness, float $most): CssColor => $at($lightness, min($brand->chroma, $most));
        $text = self::fit($shade(...$mode['text']), $mode['isDark'], $behind, 4.5, $mode['tint']);
        $ring = self::fit($shade(...$mode['ring']), $mode['isDark'], $mode['surfaces'], 3);
        $chart = self::fit($shade(...$mode['chart']), $mode['isDark'], $mode['surfaces'], 3);

        return array_map(fn (array $rgb): string => sprintf('#%02x%02x%02x', ...$rgb), ['solid' => $solid, 'foreground' => $foreground, 'text' => $text, 'onText' => self::textOn($text), 'ring' => $ring, 'chart' => $chart]);
    }

    /**
     * @param  Rgb  $solid
     * @return Rgb
     */
    private static function textOn(array $solid): array
    {
        return self::contrast(self::WHITE, $solid) >= self::contrast(self::DARK_TEXT, $solid) ? self::WHITE : self::DARK_TEXT;
    }

    /**
     * Moves the color until it holds the ratio on each background, and on its own tint over them.
     *
     * @param  list<Rgb>  $backgrounds
     * @return Rgb
     */
    private static function fit(CssColor $color, bool $lightens, array $backgrounds, float $ratio, float $tint = 0): array
    {
        $lightness = min(max($color->lightness, 0.0), 1.0);
        while (true) {
            $shown = (new CssColor($lightness, $color->chroma, $color->hue))->toRgb();
            $isAtEnd = $lightens ? $lightness >= 1 : $lightness <= 0;
            if ($isAtEnd || array_all($backgrounds, fn (array $background): bool => self::contrast($shown, $background) >= $ratio && self::contrast($shown, self::over($shown, $background, $tint)) >= $ratio)) {
                return $shown;
            }
            $lightness = min(max($lightness + ($lightens ? 0.005 : -0.005), 0.0), 1.0);
        }
    }

    /**
     * As the browser blends them.
     *
     * @param  Rgb  $color
     * @param  Rgb  $background
     * @return Rgb
     */
    public static function over(array $color, array $background, float $opacity): array
    {
        $mix = fn (int $at): int => (int) round($color[$at] * $opacity + $background[$at] * (1 - $opacity));

        return [$mix(0), $mix(1), $mix(2)];
    }

    /**
     * @param  Rgb  $one
     * @param  Rgb  $other
     */
    public static function contrast(array $one, array $other): float
    {
        [$one, $other] = [self::luminance($one), self::luminance($other)];

        return (max($one, $other) + 0.05) / (min($one, $other) + 0.05);
    }

    /** @param Rgb $rgb */
    private static function luminance(array $rgb): float
    {
        [$red, $green, $blue] = array_map(fn (int $channel): float => $channel / 255 <= 0.04045 ? $channel / 255 / 12.92 : (($channel / 255 + 0.055) / 1.055) ** 2.4, $rgb);

        return 0.2126 * $red + 0.7152 * $green + 0.0722 * $blue;
    }
}
