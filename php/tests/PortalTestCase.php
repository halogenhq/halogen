<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Portal\Customer;
use Halogen\Tests\Fixtures\Portal\Customers;
use Halogen\Tests\Fixtures\Portal\PortalPanelProvider;
use Halogen\Tests\Fixtures\Portal\StorePanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Auth\Access\Response;
use Illuminate\Auth\Events\Login;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Gate;
use Inertia\ServiceProvider;

/** Panels whose users a guard of the application's logs in, which isn't Laravel's session guard. */
abstract class PortalTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Customers::$asked = 0;
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config([
            'auth.guards.customers' => ['driver' => 'customers', 'provider' => 'customers'],
            'auth.providers.customers' => ['driver' => 'eloquent', 'model' => Customer::class],
            'inertia.testing.ensure_pages_exist' => false,
        ]);
        Auth::viaRequest('customers', Customers::user(...));
        Gate::define('open-vault', fn (Customer $user): bool => true);
        Gate::define('open-portal', fn (Customer $user): Response => $user->role === 'barred' ? Response::deny('The account is blocked.') : Response::allow());
    }

    protected function defineWebRoutes($router): void
    {
        $router->get('login', fn (): string => "The shop's login")->name('login');
        $router->post('login/{customer}', function (Request $request, string $customer): RedirectResponse {
            $request->session()->put('customer', $customer);
            event(new Login('customers', Customer::query()->findOrFail($customer), false));

            return redirect()->intended('/');
        });
        $router->post('staff-login', function (): RedirectResponse {
            Auth::guard('web')->login(User::query()->firstOrFail());

            return redirect('/');
        });
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, PortalPanelProvider::class, StorePanelProvider::class];
    }
}
