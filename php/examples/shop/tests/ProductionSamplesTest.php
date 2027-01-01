<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Listeners\ReportLockout;
use App\Models\Product;
use App\Models\User;
use Docs\Forms\Saving;
use Docs\Production;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Console\Scheduling\Event;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Contracts\Http\Kernel;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Http\Middleware\PreventStaleDatabaseReads;
use Illuminate\Http\Middleware\TrustHosts;
use Illuminate\Http\Middleware\TrustProxies;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Facades\Facade;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Str;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;

// The samples of the pages about production, and of a form that saves itself.

it('saves a product by itself, and keeps the buttons of the short form below its fields', function () {
    /** @var TestCase $this */
    $panel = (new Saving\AdminPanelProvider(app()))->panel();
    ServesPanel::serve($panel->resources([Saving\ProductResource::class, Saving\CategoryResource::class]));
    ServesPanel::signIn(Role::Admin);

    $this->panel()->resource(Saving\ProductResource::class)->edit(Product::query()->firstOrFail())
        ->assertProp('resource.autosave', 5000)
        ->assertProp('resource.formActionsAreSticky', true)
        ->assertProp('panel.withoutUnsavedChangesAlerts', true);
    $this->panel()->resource(Saving\CategoryResource::class)->create()->assertMissingProp('resource.formActionsAreSticky');
});

it('keeps the revenue, and sends the overview with the page', function () {
    /** @var TestCase $this */
    ServesPanel::serve(ServesPanel::panel()->pages([Production\ShopDashboard::class]));
    ServesPanel::signIn(Role::Admin);

    $page = $this->panel()->get('');
    expect($page->prop('deferredProps'))->toBeNull()
        ->and($page->prop('dashboard.widgets'))->toHaveCount(3);
});

it('deletes a user with what the panel keeps about them', function () {
    ServesPanel::serve(ServesPanel::panel());
    $user = User::factory()->create();

    app(Production\Erasure\EraseUser::class)->handle($user);

    expect($user->fresh())->toBeNull();
});

it('works with models that load no relation by themselves', function () {
    /** @var TestCase $this */
    ServesPanel::signIn(Role::Admin);
    Model::shouldBeStrict();

    try {
        foreach ([CustomerResource::class, OrderResource::class, ProductResource::class] as $resource) {
            $pages = $this->panel()->resource($resource);
            $record = app($resource)->model()::query()->firstOrFail();
            expect($pages->index()->prop('records.data'))->not->toBeEmpty()
                ->and($pages->edit($record)->prop('record'))->not->toBeEmpty();
        }
    } finally {
        Model::shouldBeStrict(false);
    }
});

it('holds a session longer, and waits for it less', function () {
    $lock = (new Production\Locked\AdminPanelProvider(app()))->panel()->definition()->security->sessionLock;

    expect([$lock?->seconds, $lock?->wait])->toBe([30, 5]);
});

it('reads from the primary for ten seconds after a write', function () {
    $panel = (new Production\Replicas\AdminPanelProvider(app()))->panel()->definition();

    expect($panel->serving->middleware)->toBe([PreventStaleDatabaseReads::class.':10']);
});

it('opens the panel on a host of its own', function () {
    ServesPanel::serve(Production\OwnDomain\AdminPanelProvider::class);

    get('https://admin.shop.example.com/login')->assertOk();
    get('http://localhost/login')->assertNotFound();
});

it('asks for the first page from the server', function () {
    config(['inertia.ssr.ensure_bundle_exists' => false]);
    Http::fake(['127.0.0.1:13714/render' => Http::response(['head' => [], 'body' => 'Drawn on the server'])]);
    ServesPanel::serve(Production\ServerRendering\AdminPanelProvider::class);
    ServesPanel::signIn(Role::Admin);

    get('/admin')->assertOk()->assertSee('Drawn on the server');
});

it('answers a load balancer', function () {
    ServesPanel::serve(Production\Ready\AdminPanelProvider::class);

    get('/admin/ready')->assertNoContent();
});

it('keeps the files of the panel where the samples say', function () {
    expect((new Production\PrivateFiles\AdminPanelProvider(app()))->panel()->definition()->filesDisk)->toBe('local')
        ->and((new Production\KeptFiles\AdminPanelProvider(app()))->panel()->definition()->exportsRetention)->toBe(30);
});

it('keeps what it stores about people for the periods of the sample', function () {
    $panel = (new Production\Periods\AdminPanelProvider(app()))->panel()->definition();

    expect([$panel->activityLog?->retention, $panel->collaboration->draftRetention, $panel->exportsRetention])->toBe([365, 7, 2]);
});

it('schedules the cleanup', function () {
    require dirname(__DIR__).'/docs/routes/commands.php';

    $commands = array_map(fn (Event $event): string => Str::afterLast((string) $event->command, ' '), app(Schedule::class)->events());
    expect($commands)->toContain('halogen:prune', 'queue:prune-batches');
});

it('reports a lockout without the login', function () {
    $logged = null;
    Log::listen(function (MessageLogged $message) use (&$logged): void {
        $logged = $message;
    });

    (new ReportLockout)->handle(new Lockout(Request::create('/admin/login', 'POST', ['email' => 'olivia@example.com'], server: ['REMOTE_ADDR' => '203.0.113.7'])));

    expect($logged?->context)->toBe(['path' => 'admin/login', 'ip' => '203.0.113.7']);
});

it('reads the address of the visitor behind the load balancer, and answers its own hosts', function () {
    $shop = app();
    $deployed = require dirname(__DIR__).'/docs/bootstrap/app.php';
    Application::setInstance($shop);
    Facade::setFacadeApplication($shop);
    // Which hands the middleware its settings.
    $deployed->make(Kernel::class);

    $visit = function (string $from): ?string {
        $ip = null;
        $request = Request::create('http://shop.example.com', server: ['REMOTE_ADDR' => $from, 'HTTP_X_FORWARDED_FOR' => '203.0.113.7']);
        (new TrustProxies)->handle($request, function (Request $request) use (&$ip): Response {
            $ip = $request->ip();

            return new Response;
        });

        return $ip;
    };
    expect($visit('10.0.0.5'))->toBe('203.0.113.7')
        ->and($visit('198.51.100.2'))->toBe('198.51.100.2')
        ->and((new TrustHosts($shop))->hosts())->toContain('^shop\.example\.com$');
});
