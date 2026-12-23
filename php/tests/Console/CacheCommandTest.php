<?php

declare(strict_types=1);

use Halogen\Api\Api;
use Halogen\AssetModule;
use Halogen\Icons\IconDrawings;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\React\React;
use Halogen\Support\JsonFiles;
use Halogen\Tests\PanelTestCase;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\ServiceProvider;

uses(PanelTestCase::class);

afterEach(fn () => app(JsonFiles::class)->forget());

it('caches with the application, and clears with it', function () {
    expect(ServiceProvider::$optimizeCommands)->toHaveKey('halogen', 'halogen:cache')->and(ServiceProvider::$optimizeClearCommands)->toHaveKey('halogen', 'halogen:clear');
    expect(Artisan::call('halogen:cache'))->toBe(0);
    $files = app(JsonFiles::class);

    expect($files->isCached())->toBeTrue()->and($files->read(IconDrawings::FILE))->toHaveKey('house');
    expect(Artisan::call('halogen:clear'))->toBe(0);
    expect($files->isCached())->toBeFalse()->and($files->read(IconDrawings::FILE))->toHaveKey('house');
});

it('reads a file that changed since from the file itself', function () {
    $path = (string) tempnam(sys_get_temp_dir(), 'halogen');
    file_put_contents($path, '{"a":1}');
    app(JsonFiles::class)->cache([$path]);
    file_put_contents($path, '{"a":2}');

    expect((new JsonFiles(app(), app('files')))->read($path))->toBe(['a' => 2]);
    unlink($path);
});

it('caches a panel without pages, which has no renderer', function () {
    app(Panels::class)->add(Panel::make('feed')->accessFor('view-panel')->withoutUi()->accessTokens()->api(Api::make())->definition());

    expect(Artisan::call('halogen:cache'))->toBe(0)->and(app(JsonFiles::class)->isCached())->toBeTrue();
});

it('refuses a panel whose declarations have a problem, so that the deploy stops', function () {
    app(Panels::class)->add(Panel::make('broken')->path('broken')->renderer(React::class)->accessFor('view-panel')->assetModules([AssetModule::make('/build/missing.js')])->definition());

    expect(fn () => Artisan::call('halogen:cache'))->toThrow(InvalidDeclarations::class)
        ->and(app(JsonFiles::class)->isCached())->toBeFalse();
});
