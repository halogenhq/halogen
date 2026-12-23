<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLog;
use Halogen\Eloquent\Columns;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelProvider;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\Icon;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\ClosePublication;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\MastheadPage;
use Halogen\Tests\Fixtures\Newsroom\OpenPublication;
use Halogen\Tests\Fixtures\Newsroom\Paywall;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\PublicationProfile;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\VenueResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Route;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

beforeEach(function () {
    Gate::define('open-publication', fn (Editor $user): bool => $user->role !== 'proofreader');
    Gate::define('run-publication', fn (Editor $user): bool => $user->role === 'editor');
});

/** @param Closure(Panel): mixed $set What the panel has beside its tenants and its resources. */
function tenantPanel(Closure $set, string $id = 'desk'): void
{
    app()->register(new class(app(), $set, $id) extends PanelProvider
    {
        /** @param Closure(Panel): mixed $set */
        public function __construct(Application $app, private readonly Closure $set, private readonly string $id)
        {
            parent::__construct($app);
        }

        public function panel(): Panel
        {
            $panel = Panel::make($this->id)->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
                ->resources([ArticleResource::class, IssueResource::class, TagResource::class, VenueResource::class, StaffResource::class, SeriesResource::class]);
            ($this->set)($panel);

            return $panel;
        }
    });
    Route::getRoutes()->refreshNameLookups();
}

/** The boot check's words for a panel. */
function deskFaults(?Closure $set, string $id = 'desk'): string
{
    try {
        $set === null || tenantPanel($set, $id);
        config(['app.debug' => true]);
        app()->instance(PanelDefinition::class, app(Panels::class)->get($id));
        app()->forgetInstance(PanelResources::class);
        app(PanelResources::class);
    } catch (InvalidDeclarations|LogicException $invalid) {
        return $invalid->getMessage();
    }

    return '';
}

it('names a tenant by the column that the panel chooses', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenant(Publication::class, slugAttribute: fn (Columns $publications) => $publications->id)->tenantRoutePrefix('paper'));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $issue = issue($forge, 'Spring');
    actingAs(editor($forge));

    get('/desk')->assertRedirect("/desk/paper/{$forge->id}");
    $props = wire(propsOf(get("/desk/paper/{$forge->id}/issues"), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.data.*.id'))->toBe([$issue->id])
        ->and(data_get($props, 'panel.path'))->toBe("/desk/paper/{$forge->id}")
        ->and(data_get($props, 'panel.navigation.0.items.1.url'))->toBe("/desk/paper/{$forge->id}/issues");
    get('/desk/paper/forge/issues')->assertNotFound();
    get("/desk/paper/{$forge->id}abc/issues")->assertNotFound();
    get("/desk/paper/{$anvil->id}/issues")->assertNotFound();
    get("/desk/{$forge->id}/issues")->assertNotFound();
});

it('answers each tenant on a host of its own', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->tenantRegistration(OpenPublication::class)->domain('press.test')->path('desk'));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    publication('no label');
    $issue = issue($forge, 'Spring');
    $theirs = issue($anvil, 'Autumn');
    $editor = editor($forge, $anvil);
    $editor->publications()->attach(Publication::query()->where('slug', 'no label')->sole());

    get('http://press.test/desk/login')->assertOk();
    get('http://forge.press.test/desk/login')->assertRedirect('http://press.test/desk/login');
    get('http://forge.press.test/desk/issues')->assertRedirect('http://press.test/desk/login');
    // Another host is no place to go after a login.
    post('http://press.test/desk/login', ['email' => $editor->email, 'password' => 'secret-password'])->assertRedirect('http://forge.press.test/desk/issues');

    $props = wire(propsOf(get('http://forge.press.test/desk/issues'), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.data.*.id'))->toBe([$issue->id])
        ->and(data_get($props, 'panel.path'))->toBe('/desk')
        ->and(data_get($props, 'panel.tenant.menu.registration.url'))->toBe('http://press.test/desk/new');
    get("http://forge.press.test/desk/issues/{$theirs->id}/edit")->assertNotFound();
    get('http://gazette.press.test/desk/issues')->assertNotFound();
    get('http://press.test/desk/issues')->assertNotFound();
    get('http://evil.test/desk/issues')->assertNotFound();
    get('http://forge.press.test/desk/issues', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Index', 'X-Inertia-Partial-Data' => 'tenants'])
        ->assertJsonPath('props.tenants', [['name' => 'The Anvil', 'url' => 'http://anvil.press.test/desk/issues']]);
    patchJson("http://forge.press.test/desk/issues/{$issue->id}", ['title' => 'Summer'])->assertRedirect("http://forge.press.test/desk/issues/{$issue->id}/edit");

    // A fetch can't follow the browser to another host.
    get('http://press.test/desk', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk')])
        ->assertStatus(409)->assertHeader('X-Inertia-Location', 'http://anvil.press.test/desk');
});

it('leads a login only to a page of the panel', function (string $intended, bool $isOurs) {
    tenantPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test')->path('desk'));
    $editor = editor(publication('forge'));
    session(['url.intended' => $intended]);

    post('http://press.test/desk/login', ['email' => $editor->email, 'password' => 'secret-password'])->assertRedirect($isOurs ? $intended : 'http://press.test/desk');
})->with([
    ['http://forge.press.test/desk/issues', true],
    ['http://press.test/desk/new', true],
    ['http://forge.press.test/elsewhere', false],
    ['http://a.forge.press.test/desk', false],
    ['http://forge.press.test.evil.test/desk', false],
    ['http://user@evil.test/desk?.press.test/desk', false],
    ['javascript://forge.press.test/desk/%0aalert(1)', false],
]);

it("shows the tenant menu's items to those who may use them", function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantRegistration(OpenPublication::class)->tenantProfile(PublicationProfile::class)->tenantBillingProvider(Paywall::class)->tenantBillingRouteSlug('plan')
        ->tenantMenuItems([MenuItem::make('Read it')->url('https://example.com')->icon(Icon::Globe), MenuItem::action(ClosePublication::class)]));
    $forge = publication('forge');
    $editor = editor($forge);
    actingAs($editor);

    $menu = fn (): mixed => data_get(wire(propsOf(get('/desk/forge'), 'DashboardProps')), 'panel.tenant.menu');
    expect(data_get($menu(), 'items.*.label'))->toBe(['Read it', 'Close publication'])
        ->and(data_get($menu(), 'billing'))->toBe(['label' => 'Billing', 'icon' => 'credit-card', 'url' => '/desk/forge/plan'])
        ->and(data_get($menu(), 'profile.url'))->toBe('/desk/forge/masthead')
        ->and(data_get($menu(), 'registration.url'))->toBe('/desk/new')
        ->and(array_keys((array) data_get($menu(), 'iconNodes')))->toContain('globe', 'credit-card');
    post('/desk/forge/tenant-menu/actions/close-publication')->assertRedirect();
    expect($forge->refresh()->name)->toBe('Closed');

    $editor->update(['role' => 'proofreader']);
    expect(array_intersect_key((array) $menu(), ['profile' => 1, 'registration' => 1]))->toBe([])->and(data_get($menu(), 'items.*.label'))->toBe(['Read it']);
    $forge->forceFill(['name' => 'Open'])->save();
    postJson('/desk/forge/tenant-menu/actions/close-publication')->assertForbidden();
    get('/desk/forge/masthead')->assertForbidden();
    get('/desk/new')->assertForbidden();
    expect($forge->refresh()->name)->toBe('Open');
});

it('opens a tenant outside every tenant, and leads to it', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantRegistration(OpenPublication::class));
    $editor = editor();
    actingAs($editor);

    get('/desk')->assertRedirect('/desk/new');
    $props = wire(propsOf(get('/desk/new'), 'PagesShowProps'));
    expect(data_get($props, 'panel.tenant', false))->toBeNull()
        ->and(data_get($props, 'panel.userMenu'))->toBe([])
        ->and(data_get($props, 'panel.path'))->toBe('/desk');

    foreach (['new', 'NEW', 'login', 'uploads', 'locale', 'tenant-menu', 'manifest.webmanifest'] as $slug) {
        patchJson('/desk/new', ['name' => 'The Forge', 'slug' => $slug])->assertStatus(422)->assertJsonValidationErrors('slug');
    }
    patchJson('/desk/new', ['name' => 'The Forge', 'slug' => 'forge'])->assertRedirect('/desk/forge');
    expect($editor->publications()->pluck('slug')->all())->toBe(['forge']);
    get('/desk/forge/new')->assertNotFound();
});

it('saves the profile of the open tenant alone', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantProfile(PublicationProfile::class));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs(editor($forge));

    patchJson('/desk/forge/masthead', ['name' => 'Ours'])->assertRedirect('/desk/forge/masthead');
    patchJson('/desk/anvil/masthead', ['name' => 'Ours'])->assertNotFound();
    expect($forge->refresh()->name)->toBe('Ours')->and($anvil->refresh()->name)->toBe('The Anvil');
    expect(data_get(wire(propsOf(get('/desk/forge'), 'DashboardProps')), 'panel.navigation.0.items.*.url'))->not->toContain('/desk/forge/masthead');
});

it('keeps a tenant that has not paid to its billing page', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription()->tenantProfile(PublicationProfile::class)->pages([MastheadPage::class]));
    [$forge, $anvil, $gazette] = [publication('forge'), publication('anvil'), publication('gazette')];
    $issue = issue($anvil, 'Autumn');
    actingAs(editor($forge, $anvil));

    get('/desk/forge/issues')->assertOk();
    get('/desk/forge/billing')->assertRedirect('https://pay.example.com/forge');
    get('/desk/gazette/billing')->assertNotFound();

    foreach (['', '/issues', "/issues/{$issue->id}/edit", '/press/masthead'] as $page) {
        get("/desk/anvil{$page}")->assertRedirect('/desk/anvil/billing')->assertSessionHas('inertia.flash_data.toasts.0.status', 'warning');
    }
    getJson('/desk/anvil/issues')->assertStatus(402);
    patchJson("/desk/anvil/issues/{$issue->id}", ['title' => 'Free'])->assertStatus(402);
    postJson("/desk/anvil/issues/{$issue->id}/actions/delete")->assertStatus(402);
    from('/desk/anvil/issues')->patch("/desk/anvil/issues/{$issue->id}", ['title' => 'Free'])->assertRedirect('/desk/anvil/billing');
    expect($issue->refresh()->title)->toBe('Autumn');

    get('/desk/anvil/billing')->assertRedirect('https://pay.example.com/anvil');
    get('/desk/anvil/masthead')->assertOk();
    post('/desk/anvil/logout')->assertRedirect('/desk/login');
});

it('asks a tenant to pay for what a resource says, and for what it reads through another', function () {
    $paid = new class extends IssueResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }
    };
    app()->bind(IssueResource::class, fn () => $paid);
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([SelectColumn::relationship($article->issue->title)])->filters([SelectFilter::relationship($article->issue->title)]);
        }
    });
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    $anvil = publication('anvil');
    issue($anvil, 'Autumn');
    actingAs(editor($anvil));

    get('/desk/anvil/venues')->assertOk();
    get('/desk/anvil/articles')->assertOk();
    get('/desk/anvil/issues')->assertRedirect('/desk/anvil/billing');
    getJson('/desk/anvil/articles/fields/issue_id/options?search=')->assertStatus(402);
    getJson('/desk/anvil/articles/filters/issue_id/options?search=')->assertStatus(402);
    getJson('/desk/anvil/articles/columns/issue_id/options')->assertStatus(402);
});

it('keeps the views that a user saves to the tenant, those of everyone too', function () {
    tenantPanel(fn (Panel $panel) => $panel->savedViews());
    actingAs(editor(publication('forge'), publication('anvil')));
    postJson('/desk/forge/issues/saved-views', ['name' => 'Spring', 'query' => 'search=Spring', 'isDefault' => true])->assertRedirect();
    $view = SavedView::query()->sole();
    $view->update(['shared' => true]);
    $views = fn (string $tenant): mixed => data_get(wire(propsOf(get("/desk/{$tenant}/issues?page=1"), 'ResourcesIndexProps')), 'savedViews.views.*.name');

    expect($views('forge'))->toBe(['Spring'])->and($views('anvil'))->toBe([]);
    get('/desk/anvil/issues')->assertOk();
    patchJson("/desk/anvil/issues/saved-views/{$view->id}", ['name' => 'Taken'])->assertNotFound();
    deleteJson("/desk/anvil/issues/saved-views/{$view->id}")->assertNotFound();
    expect(SavedView::query()->sole()->name)->toBe('Spring');
});

it('searches the open tenant alone, and lists neither there nor in the log what it has not paid for', function (bool $isPaid) {
    $issues = new class extends IssueResource
    {
        public static bool $isPaid = false;

        public function globalSearch(Columns $issue): GlobalSearch
        {
            return GlobalSearch::make([$issue->title]);
        }

        public function requiresTenantSubscription(): bool
        {
            return self::$isPaid;
        }
    };
    $issues::$isPaid = $isPaid;
    app()->bind(IssueResource::class, fn () => $issues);
    Gate::define('view-activity', fn (): bool => true);
    tenantPanel(fn (Panel $panel) => $panel->tenant(Publication::class, slugAttribute: fn (Columns $publications) => $publications->id)
        ->tenantBillingProvider(Paywall::class)->activityLog()->activityLogPageFor('view-activity'));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    foreach ([[$forge, 'Spring'], [$anvil, 'Spring sale']] as [$publication, $title]) {
        app(ActivityLog::class)->record('counted', IssueResource::class, issue($publication, $title), $editor->id, $publication, 'desk');
    }
    actingAs($editor);

    $found = fn (Publication $in): mixed => data_get(getJson("/desk/{$in->id}/global-search?search=Spring")->assertOk()->json(), '*.results.*.title');
    $logged = fn (Publication $in): mixed => data_get(wire(propsOf(get("/desk/{$in->id}/activity"), 'ActivityIndexProps')), 'records.data.*.event');
    expect([$found($forge), $found($anvil)])->toBe([['Spring'], $isPaid ? [] : ['Spring sale']])
        ->and([$logged($forge), $logged($anvil)])->toBe([['counted'], $isPaid ? [] : ['counted']]);
    expect(app(CurrentTenant::class)->run('desk', $forge, fn (): string => ActivityLog::url()))->toBe("http://localhost/desk/{$forge->id}/activity");
})->with(['open to all' => false, 'for those who pay' => true]);

it("runs the host's middleware in its order", function () {
    $seen = [];
    foreach (['every', 'members', 'tenants'] as $name) {
        app()->bind("seen.{$name}", function () use ($name, &$seen): object {
            return new class($name, $seen)
            {
                /** @param list<string> $seen */
                public function __construct(private readonly string $name, private array &$seen) {}

                public function handle(Request $request, Closure $next): Response
                {
                    $this->seen[] = $this->name.':'.(app(CurrentTenant::class)->get()?->tenantName() ?? '-');

                    /** @var Response */
                    return $next($request);
                }
            };
        });
    }
    tenantPanel(fn (Panel $panel) => $panel->middleware(['seen.every'])->authMiddleware(['seen.members'])->tenantMiddleware(['seen.tenants']));
    get('/desk/forge/issues')->assertRedirect('/desk/login');
    expect($seen)->toBe(['every:-']);

    $seen = [];
    actingAs(editor(publication('forge')));
    get('/desk/forge/issues')->assertOk();
    expect($seen)->toBe(['every:-', 'members:-', 'tenants:The Forge']);

    $seen = [];
    publication('anvil');
    get('/desk/anvil/issues')->assertNotFound();
    expect($seen)->toBe(['every:-', 'members:-']);
});

it('hides the tenant menu, or the switcher alone', function (string $setter, ?array $menu) {
    tenantPanel(fn (Panel $panel) => $panel->{$setter}());
    actingAs(editor(publication('forge'), publication('anvil')));

    $props = wire(propsOf(get('/desk/forge'), 'DashboardProps'));
    expect(data_get($props, 'panel.tenant.menu'))->toBe($menu);
    get('/desk/forge', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'tenants'])
        ->assertJsonMissingPath('props.tenants');
    get('/desk/anvil')->assertOk();
})->with([['withoutTenantMenu', null], ['withoutTenantSwitcher', ['withoutSwitcher' => true]]]);

it('refuses a panel whose tenants it can not serve', function (Closure $set, string $problem) {
    expect(deskFaults($set))->toContain($problem);
})->with([
    [fn (Panel $panel) => $panel->requiresTenantSubscription(), 'Add `tenantBillingProvider()`.'],
    [fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->tenantRoutePrefix('paper'), 'so tenantRoutePrefix() has no path to change'],
    [fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->tenantBillingRouteSlug('issues'), "the tenants' billing"],
    [fn (Panel $panel) => $panel->tenantMenuItems([MenuItem::make('Out')->url('javascript:alert(1)')]), 'tenantMenuItems()'],
]);

it('refuses what only a panel with tenants has', function () {
    app()->register(new class(app()) extends PanelProvider
    {
        public function panel(): Panel
        {
            return Panel::make('plain')->renderer(PlainRenderer::class)->accessFor('open-admin')->withoutTenantMenu();
        }
    });

    expect(deskFaults(null, 'plain'))->toContain('withoutTenantMenu(): the [plain] panel has no tenants');
});

it('refuses two panels of one address', function () {
    tenantPanel(fn (Panel $panel) => $panel->path('newsroom'));
})->throws(LogicException::class, 'have the same address [/newsroom]');
