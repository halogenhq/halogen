<?php

declare(strict_types=1);

use Halogen\Action\Page;
use Halogen\ActivityLog\ActivityLog;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\SparklineEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\InvalidDeclarations;
use Halogen\Navigation\MenuItem;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\PanelProvider;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\PanelServices;
use Halogen\SavedViews\SavedView;
use Halogen\Schema\Icon;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\ArticleTable;
use Halogen\Tests\Fixtures\Newsroom\ClosePublication;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\EditorChoice;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\MastheadPage;
use Halogen\Tests\Fixtures\Newsroom\Move;
use Halogen\Tests\Fixtures\Newsroom\OpenPublication;
use Halogen\Tests\Fixtures\Newsroom\Paywall;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\PublicationProfile;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Http\Request;
use Illuminate\Routing\Router;
use Illuminate\Support\Facades\Gate;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\put;
use function Pest\Laravel\travelTo;
use function Pest\Laravel\withCookie;

uses(NewsroomTestCase::class);

beforeEach(function () {
    Gate::define('open-publication', fn (Editor $user): bool => $user->role !== 'proofreader');
    Gate::define('run-publication', fn (Editor $user): bool => $user->role === 'editor');
});

/** The boot check's words for a panel. */
function deskFaults(?Closure $set, string $id = 'desk'): string
{
    try {
        $set === null || tenantPanel($set, $id);
        config(['app.debug' => true]);
        app()->instance(PanelDefinition::class, app(Panels::class)->get($id));
        PanelServices::forget(app());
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
            return Table::make([SelectColumn::relationship($article->issue->title)])->filters([SelectFilter::relationship($article->issue->title)])->recordActions([Move::class]);
        }
    });
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    $anvil = publication('anvil');
    $editor = editor($anvil);
    $article = Article::query()->create(['issue_id' => issue($anvil, 'Autumn')->id, 'author_id' => $editor->id, 'title' => 'Hello']);
    actingAs($editor);

    get('/desk/anvil/venues')->assertOk();
    get('/desk/anvil/articles')->assertOk();
    get('/desk/anvil/issues')->assertRedirect('/desk/anvil/billing');
    getJson('/desk/anvil/articles/fields/issue_id/options?search=')->assertStatus(402);
    getJson('/desk/anvil/articles/filters/issue/options?search=')->assertStatus(402);
    getJson('/desk/anvil/articles/columns/issue_id/options')->assertStatus(402);
    getJson("/desk/anvil/articles/{$article->id}/actions/move/fields/issue_id/options")->assertStatus(402);
});

it('asks a tenant to pay for a choice wherever the panel offers it, and for nothing beside it', function () {
    app()->bind(StaffResource::class, fn () => new class extends StaffResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }
    });
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function form(Columns $issue): Form
        {
            return Form::make([
                TextInput::make($issue->title)->required(),
                Repeater::hasMany($issue->articles, fn (Columns $article): array => [
                    TextInput::make($article->title)->required(),
                    Select::relationship($article->author->name)->required()->createOptionForm(),
                ]),
            ]);
        }
    });
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([TextInputColumn::make($article->title)])->filters([SelectFilter::relationship($article->author->name)->preload()]);
        }
    });
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    actingAs($editor);

    foreach ([[$forge, 200], [$anvil, 402]] as [$publication, $status]) {
        $issue = issue($publication, 'Autumn');
        $article = Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Hello']);
        $desk = "/desk/{$publication->slug}";
        foreach ([
            "{$desk}/issues/fields/articles.author_id/options",
            "{$desk}/issues/fields/articles.author_id/option-form",
            "{$desk}/issues/{$issue->id}/relations/articles/fields/author_id/options",
            "{$desk}/articles/filters/author/options",
        ] as $url) {
            expect(getJson($url)->getStatusCode())->toBe($status, $url);
        }

        $filters = data_get(wire(propsOf(get("{$desk}/articles"), 'ResourcesIndexProps')), 'filters');
        expect(str_contains((string) json_encode($filters), $editor->name))->toBe($status === 200);
        patchJson("{$desk}/articles/{$article->id}/columns/title", ['value' => 'Renamed'])->assertRedirect("http://localhost{$desk}/articles");
        expect($article->refresh()->title)->toBe('Renamed');
        $author = editor($publication);
        $saved = patchJson("{$desk}/articles/{$article->id}", ['title' => 'Again', 'issue_id' => $issue->id, 'author_id' => $author->id]);
        $status === 200 ? $saved->assertRedirect() : $saved->assertJsonValidationErrorFor('author_id');
        patchJson("{$desk}/articles/{$article->id}", ['title' => 'Again', 'issue_id' => $issue->id, 'author_id' => $article->refresh()->author_id])->assertRedirect();
    }
});

it('keeps the views that a user saves to the tenant, those of everyone too', function () {
    tenantPanel(fn (Panel $panel) => $panel->savedViews());
    actingAs(editor(publication('forge'), publication('anvil')));
    postJson('/desk/forge/issues/saved-views', ['name' => 'Spring', 'query' => 'search=Spring', 'isDefault' => true])->assertRedirect();
    $view = SavedView::query()->sole();
    $view->update(['shared' => true]);
    $views = fn (string $tenant): mixed => data_get(wire(propsOf(get("/desk/{$tenant}/issues?page=1"), 'ResourcesIndexProps')), 'savedViews.views.*.name');

    expect($views('forge'))->toBe(['Spring'])->and($views('anvil'))->toBe([]);
    getJson('/desk/forge/saved-views')->assertJsonPath('0.listUrl', '/desk/forge/issues');
    getJson('/desk/anvil/saved-views')->assertExactJson([]);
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

it('keeps what a tenant has to pay for from the pages of other records', function () {
    travelTo('2026-03-15 12:00:00');
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }

        public function infolist(Columns $article): Infolist
        {
            return Infolist::make([TextEntry::make($article->title)]);
        }

        public function headerWidgets(): array
        {
            return [];
        }
    });
    app()->bind(SeriesResource::class, fn () => new class extends SeriesResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }
    });
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function infolist(Columns $issue): Infolist
        {
            return Infolist::make([
                TextEntry::make($issue->title),
                TextEntry::count($issue->articles),
                SparklineEntry::trend($issue->articles->created_at)->last(2),
                RepeatableEntry::relationship($issue->articles)->schema(Article::class, fn (Columns $article): array => [TextEntry::make($article->title)]),
            ]);
        }

        public function headerWidgets(): array
        {
            return [ArticleTable::make()->on(Page::View)->eager()];
        }
    });
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    $issues = array_map(fn (Publication $publication): Issue => issue($publication, 'Autumn'), ['forge' => $forge, 'anvil' => $anvil]);
    foreach ($issues as $issue) {
        Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Hello']);
    }
    actingAs($editor);

    $page = function (string $in) use ($issues): array {
        $props = wire(propsOf(get("/desk/{$in}/issues/{$issues[$in]->id}")->assertOk(), 'ResourcesViewProps'));

        return array_map(fn (string $at): mixed => data_get($props, $at), ['record.articles_count', 'record.articles_trend_created_at', 'record.articles.*.values.title', 'relationManagers.*.name', 'headerWidgets.*.component']);
    };
    expect($page('forge'))->toBe([1, [0, 1], ['Hello'], ['series'], ['TableWidget']])
        ->and($page('anvil'))->toBe([null, null, [], [], []]);
});

it('peeks at a record of the tenant that the tenant has paid for', function () {
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }

        public function infolist(Columns $issue): Infolist
        {
            return Infolist::make([TextEntry::make($issue->title)]);
        }
    });
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function infolist(Columns $article): Infolist
        {
            return Infolist::make([TextEntry::relationship($article->issue->title)->peek()]);
        }
    });
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    actingAs($editor);
    $peeks = [];
    foreach ([$forge, $anvil] as $publication) {
        $issue = issue($publication, 'Autumn');
        $article = Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Hello']);
        $peeks[$publication->slug] = data_get(wire(propsOf(get("/desk/{$publication->slug}/articles/{$article->id}")->assertOk(), 'ResourcesViewProps')), 'record.$peeks.issue__title');
        getJson("/desk/{$publication->slug}/issues/{$issue->id}/peek")->assertStatus($publication->is($forge) ? 200 : 402);
        // Another tenant's record.
        getJson('/desk/forge/issues/'.issue($anvil, 'Embargoed')->id.'/peek')->assertNotFound();
    }

    expect($peeks['forge'])->toEndWith('/peek')->and($peeks['anvil'])->toBeNull();
});

it('offers all that a page asks for which opens before a tenant pays', function () {
    $registration = new class extends EditorChoice
    {
        public function slug(): string
        {
            return 'new';
        }
    };
    $profile = new class extends EditorChoice
    {
        public function slug(): string
        {
            return 'masthead';
        }
    };
    $other = new class extends EditorChoice
    {
        public function slug(): string
        {
            return 'other';
        }

        public function requiresTenantSubscription(): bool
        {
            return false;
        }
    };
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->requiresTenantSubscription()
        ->tenantRegistration($registration::class)->tenantProfile($profile::class)->pages([$other::class]));
    actingAs($editor = editor(publication('anvil')));

    foreach (['/desk/new', '/desk/anvil/masthead'] as $page) {
        getJson("{$page}/fields/slug/options")->assertOk()->assertJsonPath('0.label', $editor->name);
        patchJson($page, ['slug' => (string) $editor->id])->assertRedirect();
    }
    getJson('/desk/anvil/other/fields/slug/options')->assertStatus(402);
    patchJson('/desk/anvil/other', ['slug' => (string) $editor->id])->assertJsonValidationErrorFor('slug');
});

it('asks a tenant to pay for what is nested under a resource that it pays for', function () {
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function requiresTenantSubscription(): bool
        {
            return true;
        }

        public function relationManagers(): array
        {
            return [];
        }

        public function recordSubNavigation(): array
        {
            return [];
        }
    });
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function parentRelationship(Columns $article): Relation
        {
            return $article->issue;
        }

        public function globalSearch(Columns $article): GlobalSearch
        {
            return GlobalSearch::make([$article->title]);
        }
    });
    Gate::define('view-activity', fn (): bool => true);
    tenantPanel(fn (Panel $panel) => $panel->tenantBillingProvider(Paywall::class)->activityLog()->activityLogPageFor('view-activity'));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    foreach ([$forge, $anvil] as $publication) {
        $article = Article::query()->create(['issue_id' => issue($publication, 'Spring')->id, 'author_id' => $editor->id, 'title' => 'Hello']);
        app(ActivityLog::class)->record('counted', ArticleResource::class, $article, $editor->id, $publication, 'desk');
    }
    actingAs($editor);

    $found = fn (string $in): mixed => data_get(getJson("/desk/{$in}/global-search?search=Hello")->assertOk()->json(), '*.results.*.title');
    $logged = fn (string $in): mixed => data_get(wire(propsOf(get("/desk/{$in}/activity"), 'ActivityIndexProps')), 'records.data.*.event');
    expect([$found('forge'), $found('anvil')])->toBe([['Hello'], []])
        ->and([$logged('forge'), $logged('anvil')])->toBe([['counted'], []]);
});

it("exports a tenant's entries from a panel that lets its readers", function () {
    tenantPanel(fn (Panel $panel) => $panel->activityLog()->activityLogPageFor('open-admin')->activityLogExportFor('open-admin'));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    foreach ([[$forge, 'Spring'], [$anvil, 'Autumn']] as [$publication, $title]) {
        app(ActivityLog::class)->record('counted', IssueResource::class, issue($publication, $title), $editor->id, $publication, 'desk');
    }

    $asked = ['query' => 'filter[resource][]=issues', 'columns' => ['record']];
    $link = (string) postJson('/desk/forge/activity/exports', $asked, ['X-Inertia' => 'true'])->assertConflict()->headers->get('X-Inertia-Location');
    expect(get($link)->assertOk()->streamedContent())->toBe("\u{FEFF}Record\r\nSpring\r\n");
    $events = fn (string $in): mixed => data_get(wire(propsOf(get("/desk/{$in}/activity"), 'ActivityIndexProps')), 'records.data.*.event');
    expect([$events('forge'), $events('anvil')])->toBe([['export_downloaded', 'counted'], ['counted']]);
});

it('leaves out a tenant whose key no host can name', function () {
    tenantPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test')->path('desk'));
    $audio = publication('Audio');
    actingAs(editor($audio, publication('forge')));

    get('http://press.test/desk')->assertRedirect('http://forge.press.test/desk');
    get('http://Audio.press.test/desk')->assertNotFound();
    get('http://forge.press.test/desk', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('desk'), 'X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'tenants'])
        ->assertJsonPath('props.tenants', []);
});

it("paints, logs in and logs in one language on a tenant's host", function () {
    Gate::define('view-activity', fn (): bool => true);
    tenantPanel(fn (Panel $panel) => $panel->tenantDomain('{tenant}.press.test')->domain('press.test')->path('desk')->locales(['en', 'vi'])
        ->activityLog()->activityLogPageFor('view-activity'));
    config(['session.domain' => '.press.test']);
    $forge = publication('forge');
    $editor = editor($forge);
    $issue = issue($forge, 'Spring');

    $chosen = put('http://press.test/desk/locale', ['locale' => 'vi'])->assertRedirect()->getCookie('halogen_locale');
    expect($chosen?->getDomain())->toBe('.press.test')->and($chosen?->getPath())->toBe('/desk');
    withCookie('halogen_locale', 'vi');
    get('http://forge.press.test/desk/issues')->assertRedirect('http://press.test/desk/login');
    get('http://press.test/desk/login')->assertOk()->assertSee(['<html lang="vi"', 'action="http://press.test/desk/login" data-halogen-login', 'Mật khẩu'], escape: false);
    from('http://press.test/desk/login')->post('http://press.test/desk/login', ['email' => $editor->email, 'password' => 'secret-password', 'remember' => '1'])
        ->assertRedirect('http://forge.press.test/desk/issues');

    get('http://forge.press.test/desk/issues')->assertOk()->assertSee(['<html lang="vi"', '<div class="tenant">The Forge</div>'], escape: false);
    patchJson("http://forge.press.test/desk/issues/{$issue->id}", ['title' => 'Summer'])->assertRedirect();
    $log = wire(propsOf(get('http://forge.press.test/desk/activity?filter%5Blogins%5D='), 'ActivityIndexProps'));
    expect(data_get($log, 'records.data.*.event'))->toBe(['updated', 'logged_in'])
        ->and(array_values((array) data_get($log, 'recordUrls')))->toBe(["/desk/issues/{$issue->id}", null]);
});

it('keeps the routes of whoever is logged in outside the tenant', function () {
    tenantPanel(fn (Panel $panel) => $panel->authenticatedRoutes(fn (Router $router) => $router->get('reports.csv', fn (): string => 'a report')->name('reports')));

    get('/desk/reports.csv')->assertRedirect('/desk/login');
    actingAs(user('admin'));
    get('/desk/reports.csv')->assertOk()->assertSee('a report');
    expect(route('halogen.desk.reports'))->toEndWith('/desk/reports.csv');
});
