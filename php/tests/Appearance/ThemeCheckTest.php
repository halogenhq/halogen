<?php

declare(strict_types=1);

use Halogen\Appearance\Stylesheet;
use Halogen\Appearance\ThemeCheck;
use Halogen\Appearance\ThemeFiles;
use Halogen\Colors;
use Halogen\Schema\Density;
use Halogen\Theme;

/** @return list<Stylesheet> What a renderer's stylesheet starts from. */
function coreSheets(): array
{
    return array_map(fn (string $name): Stylesheet => Stylesheet::parse((string) file_get_contents(dirname(__DIR__, 3)."/packages/core/css/{$name}.css")), ['preset', 'tokens']);
}

function themeOf(string $css, int $contract = 3): Theme
{
    $directory = (string) realpath(sys_get_temp_dir()).'/halogen-theme-'.hash('xxh64', $css);
    is_dir($directory) || mkdir($directory);
    file_put_contents("{$directory}/theme.css", $css);

    return Theme::make('soft-theme', $contract, $directory);
}

const SOFT = <<<'CSS'
    :root { --radius: 0.75rem; --primary: #6d28d9; --primary-foreground: #ffffff; --primary-hover: #5b21b6; --primary-subtle: #f3effe;
        --primary-text: #6d28d9; --ring: #2e1065; --chart-1: #7c3aed; }
    .dark { --primary: #7c3aed; --primary-foreground: #ffffff; --primary-hover: #6d28d9; --primary-subtle: #1a1230;
        --primary-text: #c4b5fd; --ring: #ddd6fe; --chart-1: #a78bfa; }
    [data-halogen-density='compact'] { --row-h: 2.25rem; --nav-item-h: 1.625rem; }
    [data-halogen-layout] { letter-spacing: 0.005em; }
    CSS;

it("reads @halogenhq/core's rules", function (string $file) {
    expect(file_get_contents(dirname(__DIR__, 2)."/resources/{$file}"))->toBe(file_get_contents(dirname(__DIR__, 3)."/packages/core/css/{$file}"));
})->with(['contrast.json', 'theme-contract.json']);

it("passes Halogen's own tokens", function () {
    expect(ThemeCheck::problems(themeOf(''), coreSheets()))->toBe([]);
});

it('passes a theme that changes the tokens of both modes', function () {
    $theme = themeOf(SOFT);
    $sheets = [...coreSheets(), ...array_values(ThemeFiles::of($theme)->sheets)];

    expect(ThemeCheck::problems($theme, coreSheets()))->toBe([])
        // --sidebar-primary refers to the theme's primary.
        ->and(ThemeCheck::tokens($sheets, $theme, isDark: false, density: Density::Comfortable))->toMatchArray(['--primary' => '#6d28d9', '--sidebar-primary' => '#6d28d9', '--radius' => '0.75rem', '--row-h' => '3rem'])
        // The theme leaves --background as it is.
        ->and(ThemeCheck::tokens($sheets, $theme, isDark: true, density: Density::Compact))->toMatchArray(['--primary' => '#7c3aed', '--background' => '#10110f', '--row-h' => '2.25rem']);

    // The theme's colors apply over its stylesheet.
    $theme->colors(Colors::make()->primary('#3654d5'));
    expect(ThemeCheck::tokens($sheets, $theme, isDark: false, density: Density::Comfortable)['--primary'])->toBe('#3654d5')
        ->and(ThemeCheck::problems($theme, coreSheets()))->toBe([]);
});

it('refuses a theme that fades its text or sets an unknown token', function () {
    expect($problems = ThemeCheck::problems(themeOf(':root { --muted-foreground: #a3a6ad; --glow: 0 0 1rem #6d28d9; }'), coreSheets()))->toContain(
        "theme.css sets --glow, which isn't a token of version 3 of the theme contract: set only its tokens.",
        '--muted-foreground on --background is 2.33:1 in light mode, under 4.5:1 (comfortable and compact).',
    )
        ->and(array_filter($problems, fn (string $problem): bool => str_contains($problem, 'dark mode')))->toBe([]);
});

it("refuses a theme that styles the renderer's markup", function () {
    $problems = ThemeCheck::problems(themeOf("[data-halogen-card][data-halogen-state='open']:hover, .dark { --radius: 0; }
        [data-halogen-card] h2, [data-slot='card'], .card, #main, h2 { margin: 0; }"), coreSheets());

    expect($problems)->toBe(array_map(
        fn (string $what): string => "theme.css selects {$what}, the renderer's own markup: style the root, .dark and the hooks of version 3 of the theme contract alone.",
        ['the element h2', 'the attribute data-slot', 'the class .card', 'the ID #main'],
    ));
});

it('says what it cannot read or serve', function () {
    expect(ThemeCheck::problems(themeOf('@import "gone.css"; :root { --primary: color-mix(in srgb, red, blue); --border: var(--gone); }', contract: 9), coreSheets()))->toContain(
        'theme.css loads [gone.css]. The theme has no gone.css.',
        'it follows version 9 of the theme contract, and this Halogen draws version 3.',
        "--primary is color-mix(in srgb, red, blue), which isn't a color that the check reads in light mode (comfortable and compact).",
    );
});

it('resolves a var() to its token or its fallback', function (string $value, ?string $expected) {
    $tokens = ['--a' => '#ffffff', '--b' => 'var(--a)', '--c' => 'var(--missing, var(--b))', '--d' => 'var(--e)', '--e' => 'var(--d)'];

    expect(ThemeCheck::substitute($tokens, $value))->toBe($expected);
})->with([
    ['var(--c)', '#ffffff'],
    ['0 0 1px var(--b)', '0 0 1px #ffffff'],
    ['var(--d)', null],
    ['var(--missing)', null],
    ['var(--a', null],
]);
