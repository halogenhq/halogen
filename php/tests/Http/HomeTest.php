<?php

declare(strict_types=1);

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\PanelTestCase;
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
