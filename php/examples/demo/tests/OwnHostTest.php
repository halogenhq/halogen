<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\User;
use App\Providers\AdminPanelProvider;
use App\Providers\WritePanelProvider;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Panels;
use Illuminate\Routing\RouteCollection;
use Illuminate\Routing\Router;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

const DESK = 'http://desk.example.com';

beforeEach(function () {
    app()->forgetInstance(Panels::class);
    $router = app(Router::class);
    $routes = new RouteCollection;
    $router->setRoutes($routes);
    $router->middleware('web')->group(base_path('routes/web.php'));
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            return (new AdminPanelProvider($this->app))->panel()->domain('desk.example.com')->path('/');
        }
    }, force: true);
    app()->register(WritePanelProvider::class, force: true);
    $routes->refreshNameLookups();
    // As `route:cache` leaves them.
    $router->setCompiledRoutes($routes->compile());
});

it('links to no other host from the root of its own', function (string $path) {
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    if ($path !== '/login') {
        actingAs($admin);
    }
    $html = (string) get(DESK.$path)->assertOk()->getContent();

    // A browser reads `//posts` as the host `posts`.
    expect(preg_match('~(?:"|&quot;)(?:http://desk\.example\.com|http:\\\\/\\\\/desk\.example\.com)?(?://|\\\\/\\\\/).{0,60}~', $html, $found) === 1 ? $found[0] : null)->toBeNull()
        ->and($html)->not->toMatch('~localhost/(admin|login|posts|forge)~');
})->with(['/login', '/forge', '/forge/posts', '/forge/tags', '/forge/posts/create', '/forge/staff', '/forge/profile']);

it('serves its messages and its servers there alone', function () {
    get(DESK.'/lang/en.js')->assertOk();
    get(DESK.'/.well-known/oauth-protected-resource/mcp')->assertOk()->assertJsonPath('resource', DESK.'/mcp')->assertJsonPath('authorization_servers.0', DESK);
    get(DESK.'/.well-known/oauth-authorization-server')->assertOk()->assertJsonPath('issuer', DESK);
    get(DESK.'/.well-known/passkey-endpoints')->assertOk();
    get(DESK.'/ready')->assertNoContent();
    get('http://localhost/lang/en.js')->assertNotFound();
});
