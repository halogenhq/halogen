<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\Panels;
use Halogen\Tests\Console\ScratchTestCase;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\File;

uses(ScratchTestCase::class);

it('writes the scripts that every implementation writes, and names the packages that they lack', function (string $for, ?array $manifest, array $written, array $unchained, array $install) {
    app(Panels::class)->add(Panel::make('admin')->renderer(PlainRenderer::class)->accessFor('open-admin')->definition());
    File::ensureDirectoryExists(base_path('stubs/halogen'));
    File::put(base_path('stubs/halogen/extensions.vite.config.stub'), "import plugin from '@acme/plugin';\nimport { defineConfig } from 'vite';\n");
    if ($manifest !== null) {
        File::put(base_path('package.json'), json_encode($manifest, JSON_THROW_ON_ERROR));
    }
    if ($for === 'next') {
        File::ensureDirectoryExists(resource_path('js'));
        File::put(resource_path('js/halogen-extensions.ts'), '');
    }
    Artisan::call($for === 'theme' ? 'make:halogen-theme' : 'make:halogen-component Rates');
    $said = (string) preg_replace('/\s+/', ' ', Artisan::output());

    expect(File::json(base_path('package.json')))->toEqual($written)
        ->and(preg_match('/npm install --save-dev ([^\]]+)\]/', $said, $named) === 1 ? explode(' ', $named[1]) : [])->toBe($install)
        ->and(preg_match_all('/to the end of the \[([^\]]+)\] script/', $said, $left) > 0 ? $left[1] : [])->toBe($unchained);
})->with(function (): iterable {
    $vectors = str_replace('@acme/renderer', '@acme/plain', (string) file_get_contents(Contract::root().'/conformance/vectors/package-scripts.json'));
    /** @var array{cases: list<array{name: string, for: string, manifest: array<string, mixed>|null, written: array<string, mixed>, unchained: list<string>, install: list<string>}>} $decoded */
    $decoded = json_decode($vectors, true, flags: JSON_THROW_ON_ERROR);
    foreach ($decoded['cases'] as ['name' => $name, 'for' => $for, 'manifest' => $manifest, 'written' => $written, 'unchained' => $unchained, 'install' => $install]) {
        yield $name => [$for, $manifest, $written, $unchained, $install];
    }
});
