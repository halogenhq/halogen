<?php

declare(strict_types=1);

use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\UserResource;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Studio\SiteCluster;
use Halogen\Tests\Fixtures\Studio\TagResource;
use Halogen\Tests\PanelTestCase;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

uses(PanelTestCase::class);

it('guides the reader of an empty panel, and says that it is open locally only while it is', function () {
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            return Panel::make('back-office')->renderer(PlainRenderer::class)->accessFor('open-admin');
        }
    }, force: true);
    Route::getRoutes()->refreshNameLookups();
    actingAs(user('admin'));

    app()->detectEnvironment(fn (): string => 'local');
    expect(wire(propsOf(get('/back-office'), 'DashboardProps')->guide ?? null))->toBe([
        'accessFile' => 'app/Providers/BackOfficePanelProvider.php',
        'dashboardCommand' => 'php artisan make:halogen-dashboard Overview --home --panel=back-office',
        'docsUrl' => 'https://halogenhq.dev/php/docs/0.x/getting-started/quickstart',
        'resourceCommand' => 'php artisan make:halogen-resource Product --panel=back-office',
        'isLocal' => true,
    ]);

    app()->detectEnvironment(fn (): string => 'production');
    expect(propsOf(get('/back-office'), 'DashboardProps')->guide ?? null)->not->toHaveProperty('isLocal');
});

it('names what a policy hides only where the panel has a place for it', function (?NavigationItem $item, array $hidden) {
    $panel = Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->resources([UserResource::class, TagResource::class])->navigationItems($item === null ? [] : [$item]);
    Gate::define('edit-site', fn (): bool => false);
    app()->register(new class(app(), $panel) extends PanelProvider
    {
        public function __construct(Application $app, private Panel $panel)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            return $this->panel;
        }
    }, force: true);
    Route::getRoutes()->refreshNameLookups();
    Gate::before(fn (User $user, string $ability): ?bool => $ability === 'viewAny' ? false : null);
    config(['app.debug' => true]);
    actingAs(user('admin'));

    expect(array_column(wire(propsOf(get('/desk'), 'DashboardProps')->hiddenResources ?? []), 'label'))->toBe($hidden);
})->with([
    'its own item' => [null, ['Users', 'Tags']],
    "the host's item" => [fn (): NavigationItem => NavigationItem::for(UserResource::class), ['Users', 'Tags']],
    "the host's item, kept from the user" => [fn (): NavigationItem => NavigationItem::for(UserResource::class)->visibleFor('edit-site'), ['Tags']],
    'a cluster that the host keeps from the user' => [fn (): NavigationItem => NavigationItem::for(SiteCluster::class)->visibleFor('edit-site'), ['Users']],
]);
