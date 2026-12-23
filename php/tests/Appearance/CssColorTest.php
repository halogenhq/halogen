<?php

declare(strict_types=1);

use Halogen\Appearance\CssColor;

// Those of csscolorparser's own tests that sRGB has.
it('reads a color as the other languages do', function (string $color, string $hex) {
    $read = CssColor::read($color);

    expect($read === null ? null : vsprintf('%02x%02x%02x', $read->toRgb()))->toBe($hex);
})->with([
    ['lab(69.75 -2.02 -16.62)', '9aacc8'],
    ['lab(36.3 -7.83 15.58)', '50593c'],
    ['lab(100% 0% 0% / 50%)', 'ffffff'],
    ['lch(39.08 38.24 143.6)', '286835'],
    ['lch(39.37 19.77 251.3deg)', '40617b'],
    ['LCH(74% 31% 99)', 'beb95e'],
    ['oklch(1 0 none)', 'ffffff'],
    ['hsl(none 0% 100%)', 'ffffff'],
    ['rgb(255 none none)', 'ff0000'],
]);

it('reads none as no alpha', function () {
    expect(CssColor::read('lab(50% 20 30 / none)')?->alpha)->toBe(0.0)->and(CssColor::parse('lab(50% 20 30 / none)'))->toBeNull();
});

it('refuses what is no color', function (string $color) {
    expect(CssColor::read($color))->toBeNull();
})->with(['laba(50% 20 30)', 'lab(50% 20)', 'lch(50% 20 nothing)', 'color-mix(in lab, red, blue)']);
