<?php

declare(strict_types=1);

use Halogen\AssetModule;
use Halogen\Eloquent\Columns;
use Halogen\HookComponent;
use Halogen\HookPage;
use Halogen\Icons\IconSet;
use Halogen\Panel;
use Halogen\Panels;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;
use Halogen\Schema\RenderHook;
use Halogen\Table\ColumnGroup;
use Halogen\Table\CustomColumn;
use Halogen\Table\CustomFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Testing\RendererConformance;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\Unbuilt;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Plugins\LinkResource;
use Halogen\Tests\Fixtures\Plugins\Redirects;
use Halogen\Tests\Fixtures\Workshop\Near;
use Halogen\Tests\WorkshopTestCase;
use Halogen\Theme;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use PHPUnit\Framework\AssertionFailedError;

uses(WorkshopTestCase::class);

/** @param array<string, mixed> $props Those of the plugin's component. */
function linked(array $props, HookComponent ...$hooks): void
{
    LinkResource::$props = $props;
    $dist = dirname(__DIR__).'/Fixtures/Plugins/dist';
    $plugin = new Redirects(also: fn (Panel $panel) => $panel->resources([LinkResource::class])->renderHooks(array_values($hooks))->assetModules([AssetModule::embedded('redirects', $dist, 'redirects.js')->schema(1)->components(['LinkField'])]));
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

it("checks the fixed props of a plugin's render hooks", function () {
    $schemas = dirname(__DIR__).'/Fixtures/Plugins/schemas';
    $hook = fn (): HookComponent => HookComponent::make(RenderHook::SidebarNavEnd, 'LinkField');
    linked(['host' => 'theforge.example'], $hook()->props(['host' => 'theforge.example']), $hook()->propsUsing(fn (Authenticatable $user, HookPage $page): array => []));
    WorkshopTestCase::assertPluginConforms('redirects', $schemas, 'linked');

    app()->forgetInstance(Panels::class);
    linked(['host' => 'theforge.example'], $hook()->props(['host' => 5]));
    expect(fn () => WorkshopTestCase::assertPluginConforms('redirects', $schemas, 'linked'))->toThrow(AssertionFailedError::class, 'link-field.schema.json refuses the props of [LinkField] in renderHooks() at [sidebarNavEnd]');
});

it("checks the props that a table gives a plugin's components", function (array $hosts, ?string $at) {
    [$column, $filter, $empty] = $hosts;
    $user = new Columns(User::class);
    LinkResource::$table = fn (): Table => Table::make([
        TextColumn::make($user->name),
        ColumnGroup::make('Links', [CustomColumn::make($user->email, 'LinkField')->props(['host' => $column])]),
    ])->filters([CustomFilter::make('near', 'LinkField', Near::class)->props(['host' => $filter])->queryUsing(fn (Builder $query) => $query)])->emptyState('LinkField', ['host' => $empty]);
    linked(['host' => 'theforge.example']);
    $check = fn () => WorkshopTestCase::assertPluginConforms('redirects', dirname(__DIR__).'/Fixtures/Plugins/schemas', 'linked');

    $at === null ? $check() : expect($check)->toThrow(AssertionFailedError::class, 'refuses the props of [LinkField] in '.LinkResource::class."::{$at}/host:");
})->with([
    'all as described' => [['a.example', 'b.example', 'c.example'], null],
    'a grouped column' => [[5, 'b.example', 'c.example'], 'table(): CustomColumn [email]'],
    'a filter' => [['a.example', 5, 'c.example'], 'table(): CustomFilter [near]'],
    'an empty state' => [['a.example', 'b.example', 5], 'table()'],
])->after(fn () => LinkResource::$table = null);

it('says what a renderer breaks of the contract', function () {
    expect(fn () => WorkshopTestCase::assertRendererConforms(PlainRenderer::class))->toThrow(AssertionFailedError::class, implode("\n- ", [
        'The renderer ['.PlainRenderer::class."] doesn't conform:",
        'its manifest has no entry [runtime/halogen-core.js], of [@halogenhq/core].',
    ]));
    $plain = new RendererConformance(new PlainRenderer)->problems();
    expect($plain)->toContain('its manifest has no entry [src/pages/Dashboard.js], of the page [Halogen/Dashboard].');
    expect($plain)->not->toContain('its manifest has no entry [src/pages/Auth/Login.js], of the page [Halogen/Auth/Login].');
    expect(new RendererConformance(new Unbuilt)->problems())->toContain(
        'its ID [un built] is no plain name, which its vendor directory needs.',
        'its bundle has no [app.js].',
        'its bundle has no [runtime/tiptap-core.js].',
        'it has no ['.dirname(__DIR__).'/Fixtures/unbuilt/ssr.js], its server module.',
        "it was built for schema version 0, and this Halogen's is 1.",
        'it has no [component.field.js.stub].',
        'it has no [theme.css.stub].',
    );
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
