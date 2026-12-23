<?php

declare(strict_types=1);

namespace Halogen\Appearance;

/**
 * The shades that the panel's tokens need of one color, in light and dark mode. Each keeps the color's hue, starts at the
 * lightness of the panel's own shade, and moves until WCAG's contrast holds on the panel's surfaces.
 *
 * @phpstan-type Rgb array{int, int, int}
 * @phpstan-type Mode array{surfaces: list<Rgb>, darkText: Rgb, isDark: bool, solid: array{float, float, float}, solidChroma: float, subtle: array{float, float, float}, text: array{float, float}, ring: array{float, float}, chart: array{float, float}}
 *
 * @internal
 */
final readonly class Palette
{
    private const array WHITE = [255, 255, 255];

    // How opaque the renderer draws a focus ring.
    private const float RING_OPACITY = 0.5;

    // Those of core's `css/tokens.css`. A solid shifts the color's lightness, and stays between two.
    private const array LIGHT = [
        'surfaces' => [[0xFA, 0xFA, 0xF9], [0xF5, 0xF5, 0xF3], self::WHITE, self::WHITE],
        'darkText' => [0x15, 0x17, 0x13],
        'isDark' => false,
        'solid' => [0.0, 0.45, 0.8],
        'solidChroma' => 1.0,
        'subtle' => [0.96, 0.2, 0.04],
        'text' => [0.5, 0.2],
        'ring' => [0.55, 0.19],
        'chart' => [0.53, 0.19],
    ];

    private const array DARK = [
        'surfaces' => [[0x10, 0x11, 0x0F], [0x14, 0x15, 0x12], [0x1B, 0x1C, 0x19], [0x21, 0x22, 0x20]],
        'darkText' => [0x10, 0x11, 0x0F],
        'isDark' => true,
        'solid' => [0.06, 0.5, 0.85],
        'solidChroma' => 0.85,
        'subtle' => [0.27, 0.25, 0.05],
        'text' => [0.78, 0.14],
        'ring' => [0.7, 0.15],
        'chart' => [0.66, 0.17],
    ];

    /**
     * @param  array<string, string>  $light  In hex: the solid, its `foreground`, `hover`, `subtle` and `text`, and the `ring` and the `chart`.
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

        return [
            "--{$name}:{$shades['solid']}",
            ...array_map(fn (string $shade): string => "--{$name}-{$shade}:{$shades[$shade]}", ['foreground', 'hover', 'subtle', 'text']),
            ...($name === 'primary' ? ["--ring:{$shades['ring']}", "--chart-1:{$shades['chart']}"] : []),
        ];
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
        $first = $start->toRgb();
        $foreground = self::contrast(self::WHITE, $first) >= self::contrast($mode['darkText'], $first) ? self::WHITE : $mode['darkText'];
        // Away from the text on it.
        $lightens = $foreground !== self::WHITE;
        [$lightness, $solid] = self::fit($start, $lightens, [$foreground], 4.5);
        [, $hover] = self::fit($at($lightness + ($lightens ? 0.05 : -0.05), $chroma), $lightens, [$foreground], 4.5);
        $subtle = $at($mode['subtle'][0], min($brand->chroma * $mode['subtle'][1], $mode['subtle'][2]))->toRgb();
        $behind = [...$mode['surfaces'], $subtle];
        $shade = fn (float $lightness, float $most): CssColor => $at($lightness, min($brand->chroma, $most));
        [, $text] = self::fit($shade(...$mode['text']), $mode['isDark'], $behind, 4.5);
        [, $ring] = self::fit($shade(...$mode['ring']), $mode['isDark'], $behind, 3, self::RING_OPACITY);
        [, $chart] = self::fit($shade(...$mode['chart']), $mode['isDark'], $mode['surfaces'], 3);

        return array_map(fn (array $rgb): string => sprintf('#%02x%02x%02x', ...$rgb), ['solid' => $solid, 'foreground' => $foreground, 'hover' => $hover, 'subtle' => $subtle, 'text' => $text, 'ring' => $ring, 'chart' => $chart]);
    }

    /**
     * @param  list<Rgb>  $backgrounds
     * @return array{float, Rgb}
     */
    private static function fit(CssColor $color, bool $lightens, array $backgrounds, float $ratio, float $opacity = 1): array
    {
        $lightness = min(max($color->lightness, 0.0), 1.0);
        while (true) {
            $shown = (new CssColor($lightness, $color->chroma, $color->hue))->toRgb();
            $isAtEnd = $lightens ? $lightness >= 1 : $lightness <= 0;
            if ($isAtEnd || array_all($backgrounds, fn (array $background): bool => self::contrast(self::over($shown, $background, $opacity), $background) >= $ratio)) {
                return [$lightness, $shown];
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
    private static function over(array $color, array $background, float $opacity): array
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
