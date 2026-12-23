<?php

declare(strict_types=1);

use Halogen\AssetModule;
use Halogen\Icons\IconSet;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Plugins\LinkResource;
use Halogen\Tests\Fixtures\Plugins\Redirects;
use Halogen\Tests\WorkshopTestCase;
use Halogen\Theme;
use PHPUnit\Framework\AssertionFailedError;

uses(WorkshopTestCase::class);

/** @param array<string, mixed> $props Those of the plugin's component. */
function linked(array $props): void
{
    LinkResource::$props = $props;
    $dist = dirname(__DIR__).'/Fixtures/Plugins/dist';
    $plugin = new Redirects(also: fn (Panel $panel) => $panel->resources([LinkResource::class])->assetModules([AssetModule::embedded('redirects', $dist, 'redirects.js')->schema(1)->components(['LinkField'])]));
    app(Panels::class)->add(Panel::make('linked')->renderer(PlainRenderer::class)->accessFor('open-admin')->plugins([$plugin])->definition());
}

it('passes a plugin whose panel boots and whose components get what their schemas describe', function () {
    linked(['host' => 'theforge.example']);

    WorkshopTestCase::assertPluginConforms('redirects', dirname(__DIR__).'/Fixtures/Plugins/schemas', 'linked');
});

it('refuses a plugin that no schema describes, or that breaks one', function () {
    linked(['host' => 5]);
    $schemas = dirname(__DIR__).'/Fixtures/Plugins/schemas';

    expect(fn () => WorkshopTestCase::assertPluginConforms('redirects', $schemas, 'linked'))->toThrow(AssertionFailedError::class, 'link-field.schema.json refuses the props of [LinkField] in '.LinkResource::class.'::form()/host')
        ->and(fn () => WorkshopTestCase::assertPluginConforms('redirects', $schemas.'/gone', 'linked'))->toThrow(AssertionFailedError::class, 'has no link-field.schema.json that describes its props.')
        ->and(fn () => WorkshopTestCase::assertPluginConforms('links', panel: 'linked'))->toThrow(AssertionFailedError::class, 'The [linked] panel has no plugin [links]: add it with plugins().');
});

it('says what a theme breaks over the stylesheet of the renderer', function () {
    $theme = Theme::make('broken', contract: 3, directory: dirname(__DIR__).'/Fixtures/Plugins/broken-theme');

    expect(fn () => WorkshopTestCase::assertThemeConforms($theme, PlainRenderer::class))->toThrow(AssertionFailedError::class, "The theme [broken] doesn't conform:");
});

it('asks an icon set for every place that a panel draws', function () {
    $set = fn (): IconSet => new IconSet('square-icons', ['square-icons-square' => [['rect', ['x' => '4', 'y' => '4', 'width' => '16', 'height' => '16']]]]);
    $whole = array_reduce(IconAlias::cases(), fn (IconSet $icons, IconAlias $place): IconSet => $icons->icon($place, new CustomIcon('square-icons-square')), $set());

    WorkshopTestCase::assertIconSetConforms($whole);
    expect(fn () => WorkshopTestCase::assertIconSetConforms($whole->icon(IconAlias::ThemeSwitcherDarkButton, Icon::Moon)))
        ->toThrow(AssertionFailedError::class, "The icon set [square-icons] doesn't conform:\n- it gives IconAlias::ThemeSwitcherDarkButton no icon that it draws, so the place keeps the renderer's own.")
        ->and(fn () => WorkshopTestCase::assertIconSetConforms(new IconSet('halogen', [])))->toThrow(AssertionFailedError::class, IconSet::RULES['id']);
});
