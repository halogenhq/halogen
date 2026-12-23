<?php

declare(strict_types=1);

use Halogen\Appearance\Stylesheet;

it('reads the token rules of a stylesheet, and the URLs that it loads', function () {
    $sheet = Stylesheet::parse(<<<'CSS'
        @import url("base.css");
        @layer theme { :root { --font-sans: Inter; } }
        @font-face { font-family: Soft; src: url(fonts/soft.woff2) format("woff2"); }
        :root, :host { --radius: 0.75rem; --primary: #6d28d9 !important; }
        [data-halogen-density="compact"] { --row-h: 2.25rem; }
        [data-halogen-sidebar] { background: url('images/grain.svg'); --sidebar: #fbfaff; }
        @media (pointer: coarse) { :root { --row-h: 3rem; } }
        CSS);

    expect($sheet->rules)->toBe([
        ['selectors' => [':root', ':host'], 'declarations' => ['--radius' => '0.75rem', '--primary' => '#6d28d9']],
        ['selectors' => ['[data-halogen-density=compact]'], 'declarations' => ['--row-h' => '2.25rem']],
        ['selectors' => ['[data-halogen-sidebar]'], 'declarations' => ['--sidebar' => '#fbfaff']],
    ])
        ->and($sheet->properties)->toBe(['--font-sans', '--radius', '--primary', '--row-h', '--sidebar', '--row-h'])
        ->and($sheet->loads)->toBe([['base.css', 'style-src'], ['fonts/soft.woff2', 'font-src'], ['images/grain.svg', 'img-src']]);
});

it('names the attributes, the classes, the IDs and the elements that a rule selects', function () {
    $sheet = Stylesheet::parse(<<<'CSS'
        [data-halogen-card]:is(.dark, :not(#main)) > h2::before { color: inherit; }
        [data-halogen-sidebar]:nth-child(2n + 1):hover { & .brand { margin: 0; } [data-icon]:hover { margin: 0; } }
        @media (width >= 40rem) { [data-slot='card'] * { margin: 0; } }
        @keyframes pulse { from { opacity: 0; } to { opacity: 1; } }
        CSS);

    expect($sheet->selected)->toBe([
        ['attribute', 'data-halogen-card'], ['class', 'dark'], ['id', 'main'], ['element', 'h2'],
        ['attribute', 'data-halogen-sidebar'], ['class', 'brand'], ['attribute', 'data-icon'],
        ['attribute', 'data-slot'],
    ]);
});

it("skips what doesn't parse", function () {
    $sheet = Stylesheet::parse('/* :root { --comment: 1; } */ } :root { color; --radius: 1rem; : red; --map: { a: b; }; --note: "}"; '
        .'--url: url( \'a\20 b.svg\' ) } .sm\:card { --x: image-set(src("c.png") 1x) ');

    expect($sheet->rules)->toBe([
        ['selectors' => [':root'], 'declarations' => ['--radius' => '1rem', '--map' => '{ a: b; }', '--note' => '"}"', '--url' => 'url( \'a\20 b.svg\' )']],
        ['selectors' => ['.sm\:card'], 'declarations' => ['--x' => 'image-set(src("c.png") 1x)']],
    ])
        ->and($sheet->loads)->toBe([['a b.svg', 'img-src'], ['c.png', 'img-src']])
        ->and($sheet->selected)->toBe([['class', 'sm:card']]);
});

it("reads a renderer's stylesheet in a fraction of PHP's default memory", function () {
    $css = implode('', array_map(fn (int $at): string => ".sm\\:p-{$at}{padding:calc(var(--spacing) * {$at});color:var(--primary)}", range(1, 4_000)));
    memory_reset_peak_usage();
    $before = memory_get_usage();
    $sheet = Stylesheet::parse($css);

    expect($sheet->selected)->toHaveCount(4_000)
        ->and(memory_get_peak_usage() - $before)->toBeLessThan(48 * 1024 ** 2);
});

it('reads a comment and a data URL of any length', function () {
    $sheet = Stylesheet::parse('/* '.str_repeat('a', 3_000_000).' * */ :root { --radius: 1rem; --grain: url(data:image/png;base64,'.str_repeat('A', 3_000_000).') }');

    expect($sheet->rules[0]['declarations']['--radius'])->toBe('1rem')->and($sheet->loads)->toHaveCount(1);
});

it('throws where preg fails, which would leave a check nothing to refuse', function () {
    $limit = (string) ini_set('pcre.backtrack_limit', '1');
    $jit = (string) ini_set('pcre.jit', '0');
    try {
        expect(fn () => Stylesheet::parse(':root { --glow: 1; }'))->toThrow(RuntimeException::class, "The stylesheet can't be read at byte 0: Backtrack limit exhausted.");
    } finally {
        ini_set('pcre.backtrack_limit', $limit);
        ini_set('pcre.jit', $jit);
    }
});
