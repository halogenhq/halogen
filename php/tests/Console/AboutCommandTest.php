<?php

declare(strict_types=1);

use Composer\InstalledVersions;
use Halogen\Api\Api;
use Halogen\AssetModule;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\React\React;
use Halogen\Support\JsonFiles;
use Halogen\Tests\PanelTestCase;
use Illuminate\Support\Facades\Artisan;

uses(PanelTestCase::class);

afterEach(fn () => app(JsonFiles::class)->forget());

function aboutHalogen(): mixed
{
    expect(Artisan::call('about', ['--only' => 'halogen', '--json' => true]))->toBe(0);

    return json_decode(Artisan::output(), true, flags: JSON_THROW_ON_ERROR);
}

it('tells `about` the version, the panels, their renderer and whether they are cached', function () {
    app(Panels::class)->add(Panel::make('feed')->accessFor('view-panel')->withoutUi()->accessTokens()->api(Api::make())->definition());

    expect(aboutHalogen())->toBe(['halogen' => ['version' => InstalledVersions::getPrettyVersion('halogen/halogen'), 'panels' => 'admin, feed', 'renderer' => 'plain', 'cache' => false]]);
    app(JsonFiles::class)->cache([]);
    expect(aboutHalogen())->toHaveKey('halogen.cache', true);
});

it('tells `about` of a panel whose declarations have a problem', function () {
    app(Panels::class)->add(Panel::make('broken')->path('broken')->renderer(React::class)->accessFor('view-panel')->assetModules([AssetModule::make('/build/missing.js')])->definition());

    expect(fn () => Artisan::call('halogen:cache'))->toThrow(InvalidDeclarations::class)
        ->and(aboutHalogen())->toHaveKey('halogen.panels', 'admin, broken');
});
