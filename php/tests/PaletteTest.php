<?php

declare(strict_types=1);

use Halogen\Appearance\Palette;

// Those that every language derives.
it('derives the shades of a color for light and dark mode', function (string $color, array $light, array $dark) {
    $palette = Palette::of($color);

    expect(array_values($palette->light ?? []))->toBe($light)->and(array_values($palette->dark ?? []))->toBe($dark);
})->with([
    ['#3654d5', ['#3654d5', '#ffffff', '#324fcf', '#ffffff', '#4364df', '#3e5ed8'], ['#4c6cd9', '#ffffff', '#aec4ff', '#171717', '#7798fb', '#668af9']],
    ['#1447e6', ['#1447e6', '#ffffff', '#2452cf', '#ffffff', '#3767de', '#3261d8'], ['#3164e7', '#ffffff', '#a2c1ff', '#171717', '#6f9bfb', '#5d8cf9']],
]);

it('reads a color in each way that CSS writes one', function (string $color) {
    expect(Palette::of($color)?->light)->toBe(Palette::of('#ff0000')?->light);
})->with(['red', '#F00', '#ff0000ff', 'rgb(255, 0, 0)', 'rgb(100% 0% 0% / 100%)', 'rgba(255 0 0 / 1)', 'hsl(0deg 100% 50%)', 'hsl(-360, 100%, 50%)', 'hwb(0 0% 0%)']);

it('takes nothing but an opaque color', function (string $color) {
    expect(Palette::of($color))->toBeNull();
})->with(['', '#ff', '#ff000080', 'rgb(0 0 0 / 50%)', 'rgb(0 0)', 'transparent', 'currentColor', 'var(--primary)', 'red;}body{display:none', 'rgb(0 0 0)}</style>', "red\n".'}', 'url(https://example.com)']);

it('keeps the text of any color readable', function (string $color) {
    $palette = Palette::of($color);
    $rgb = function (string $hex): array {
        [$red, $green, $blue] = array_map(hexdec(...), str_split(ltrim($hex, '#'), 2));

        return [(int) $red, (int) $green, (int) $blue];
    };
    foreach ([[$palette->light ?? [], [0xFF, 0xFF, 0xFF], 0.1], [$palette->dark ?? [], [0x0A, 0x0A, 0x0A], 0.2]] as [$shades, $background, $tint]) {
        expect(Palette::contrast($rgb($shades['foreground']), $rgb($shades['solid'])))->toBeGreaterThanOrEqual(4.5)
            ->and(Palette::contrast($rgb($shades['onText']), $rgb($shades['text'])))->toBeGreaterThanOrEqual(4.5)
            ->and(Palette::contrast($rgb($shades['text']), Palette::over($rgb($shades['text']), $background, $tint)))->toBeGreaterThanOrEqual(4.5)
            ->and(Palette::contrast($rgb($shades['text']), Palette::over($rgb($shades['solid']), $background, $tint)))->toBeGreaterThanOrEqual(4.5);
    }
})->with(['black', 'white', 'gold', 'lime', 'navy', 'gray', 'hotpink', 'oklch(0.7 0.4 150)']);
