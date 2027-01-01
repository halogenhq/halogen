<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Category;
use App\Models\Post;
use App\Models\Publication;
use App\Models\User;
use Composer\InstalledVersions;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\HeadlineNotice\HeadlineNotice;
use Halogen\I18n\Catalogs;
use Halogen\PanelResources;
use Halogen\Testing\HalogenPage;
use Illuminate\Auth\Access\Events\GateEvaluated;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Events\QueryExecuted;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Http\Client\Request as HttpRequest;
use Illuminate\Http\Request;
use Illuminate\Routing\UrlGenerator;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\LazyCollection;
use Laravel\Octane\Events\RequestReceived;
use Laravel\Octane\Events\RequestTerminated;
use Tests\OctaneWorker;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\artisan;
use function Pest\Laravel\get;
use function Pest\Laravel\travel;

/** @return array{sql: string, questions: list<string>} The queries and the abilities behind a reload of the props. */
function reloadOf(string $path, string $component, string ...$only): array
{
    $version = get($path)->inertiaPage()['version'];
    $asked = ['sql' => '', 'questions' => []];
    DB::listen(function (QueryExecuted $query) use (&$asked): void {
        $asked['sql'] .= "{$query->sql}\n";
    });
    Event::listen(function (GateEvaluated $event) use (&$asked): void {
        $asked['questions'][] = $event->ability;
    });
    get($path, ['X-Inertia' => 'true', 'X-Inertia-Version' => $version, 'X-Inertia-Partial-Component' => $component, 'X-Inertia-Partial-Data' => implode(',', $only)])
        ->assertOk()->assertJsonPath('component', $component)->assertJsonMissingPath('props.resource');

    return $asked;
}

function doctor(): mixed
{
    Artisan::call('halogen:doctor', ['--json' => true]);

    return json_decode(Artisan::output(), true, flags: JSON_THROW_ON_ERROR);
}

it("reads for a reload of the bell neither the page's records nor its form", function (string $page, string $component) {
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $path = str_replace('{post}', (string) Post::query()->whereRelation('publication', 'slug', 'forge')->latest('id')->firstOrFail()->id, $page);

    $asked = reloadOf($path, $component, 'unreadDatabaseNotificationsCount');

    expect($asked['sql'])->toContain('notifications')
        ->and(str_contains($asked['sql'], 'from "comments"') || str_contains($asked['sql'], 'order by'))->toBeFalse()
        ->and(array_diff($asked['questions'], ['view-panel', 'viewAny', 'view', 'update']))->toBe([]);
})->with([
    ['/admin/forge/posts', 'Halogen/Resources/Index'],
    ['/admin/forge/posts/{post}/edit', 'Halogen/Resources/Edit'],
    ['/admin/forge/posts/{post}', 'Halogen/Resources/View'],
    ['/admin/forge/categories/opinion/comments', 'Halogen/Resources/Related'],
    ['/admin/forge/staff/3/contact-details', 'Halogen/Pages/Show'],
    ['/admin/forge', 'Halogen/Dashboard'],
]);

it('asks a policy once for each answer of a page that only reads', function () {
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $asked = [];
    Event::listen(function (GateEvaluated $event) use (&$asked): void {
        $subject = $event->arguments[0] ?? null;
        $asked[] = $event->ability.' '.($subject instanceof Model ? $subject::class.spl_object_id($subject) : json_encode($subject));
    });
    get('/admin/forge/posts')->assertOk();

    // The posts' policy asks the categories' and the staff's own by itself, the plugins' other lists ask for what their first
    // pages do, and the panel's access is asked again in the tenant.
    expect($asked)->not->toBeEmpty()->and(array_values(array_diff_assoc($asked, array_unique($asked))))->toEqualCanonicalizing(['view-panel null', 'viewAny '.json_encode(Category::class), 'viewAny '.json_encode(User::class), 'viewRedirects null', ...array_fill(0, 5, 'viewOperations null'), ...array_fill(0, 3, 'viewWebhooks null')]);
});

it('finds nothing wrong with The Forge', function () {
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0);
    $report = doctor();
    $admin = data_get($report, 'panels.0');

    expect(data_get($report, 'problems'))->toBe(0)
        ->and(array_column(data_get($admin, 'plugins'), 'id'))->toBe(['redirects', 'headline-notice', 'health', 'backup', 'operations', 'webhooks', 'feature-flags', 'permissions', 'documents', 'media-library', 'email-texts', 'maps', 'barcodes', 'signature', 'tags', 'translatable'])
        ->and(data_get($admin, 'plugins.1'))->toBe(['id' => 'headline-notice', 'name' => HeadlineNotice::class, 'version' => InstalledVersions::getPrettyVersion('halogen/headline-notice'), 'schema' => 1, 'assetModules' => [['module' => '/vendor/headline-notice/headline-notice.js', 'renderer' => null]]])
        ->and(data_get($admin, 'themes'))->toBe([['id' => 'forge-theme', 'contract' => 3]])
        ->and(data_get($admin, 'resources.0.policy.0'))->toBe(['ability' => 'view_any', 'method' => 'PostPolicy::view_any'])
        ->and(data_get($admin, 'untranslated', []))->toBe([]);
});

it('finds the unique index that the tags lack, which leaves the panel ready', function () {
    Schema::table('post_tags', fn (Blueprint $table) => $table->dropUnique(['publication_id', 'name']));

    $tags = array_find(data_get(doctor(), 'panels.0.resources'), fn (mixed $resource): bool => data_get($resource, 'slug') === 'tags');
    expect(data_get($tags, 'findings'))->toBe(['[post_tags.name] is unique with no unique index on it alone or on (publication_id, name), so two saves at once can both pass the check.']);
    get('/admin/ready')->assertNoContent();
})->skip(fn (): bool => ! in_array(DB::getDriverName(), ['sqlite', 'pgsql'], true), 'The database commits as it alters a table.');

function fillTags(int $rows): void
{
    $forge = Publication::query()->where('slug', 'forge')->sole()->id;
    LazyCollection::range(DB::table('post_tags')->count() + 1, $rows)->chunk(1_000)
        ->each(fn (LazyCollection $names) => DB::table('post_tags')->insert(array_values($names->map(fn (int $at): array => ['publication_id' => $forge, 'name' => "bulk{$at}", 'handle' => "bulk{$at}"])->all())));
}

/** @return list<string> */
function growthOfTags(): array
{
    $tags = array_find(data_get(doctor(), 'panels.0.resources'), fn (mixed $resource): bool => data_get($resource, 'slug') === 'tags');

    return data_get($tags, 'growth', []);
}

// The tags' list counts and searches its rows, so its table's growth is worth a note, which stops no release.
it('stops no release over a table that grew', function () {
    fillTags(99_999);
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0)->and(Artisan::output())->not->toContain('grows');

    fillTags(100_000);
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0)->and(growthOfTags())->toBe([
        "[post_tags] holds 100,000 rows or more with no index in the list's default order, so each page sorts the rows it matches: index (publication_id, id).",
        '[post_tags.name] is searched in 100,000 rows or more, each of which a search reads: choose a searchMode() that reads an index.',
        '[post_tags] holds 100,000 rows or more, which each page of the list counts: countLimit() bounds the count, and simplePaginate() and cursorPaginate() skip it.',
    ]);
});

it('advises an index for a sort and for a relation once the table grew', function () {
    Schema::table('post_tags', function (Blueprint $table): void {
        $table->dropUnique(['publication_id', 'name']);
        $table->dropUnique(['publication_id', 'handle']);
    });
    expect(growthOfTags())->toBe([]);

    fillTags(100_000);
    expect(growthOfTags())->toContain("[post_tags.publication_id] is a relation's key with no index, which its relation managers, filters, counts and cascades look up.", '[post_tags.name] sorts the list with no index on it after [publication_id], so each sort reads the whole table.');
})->skip(fn (): bool => ! in_array(DB::getDriverName(), ['sqlite', 'pgsql'], true), 'The database commits as it alters a table.');

it('names a policy\'s method as its class spells it', function () {
    Artisan::call('halogen:doctor');

    $printed = Artisan::output();
    expect($printed)->toContain('PostPolicy::viewAny')->and($printed)->not->toContain('PostPolicy::view_any');
});

it('counts no rows to tell that it is ready', function () {
    $sql = '';
    DB::listen(function (QueryExecuted $query) use (&$sql): void {
        $sql .= "{$query->sql}\n";
    });
    get('/admin/ready')->assertNoContent();
    expect($sql)->not->toBeEmpty()->and($sql)->not->toContain('count(');
});

it('advises a production application to cache what it boots', function () {
    app()->detectEnvironment(fn (): string => 'production');

    expect((string) json_encode(data_get(doctor(), 'panels.0.findings'), JSON_UNESCAPED_SLASHES))->toContain('php artisan optimize')->toContain('is `sync`')->toContain('sends nothing');
});

it('is ready once the database has what the panel reads', function () {
    get('/admin/ready')->assertNoContent();

    Schema::table('categories', fn (Blueprint $table) => $table->renameColumn('name', 'title'));
    travel(11)->seconds();
    get('/admin/ready')->assertStatus(503);
    expect(Artisan::call('halogen:doctor'))->toBe(0)->and(Artisan::output())->toContain('has no column [name]')
        ->and(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(1);
})->skip(fn (): bool => ! in_array(DB::getDriverName(), ['sqlite', 'pgsql'], true), 'The database commits as it alters a table.');

it('boots without a form, whose words would be those of the boot', function () {
    expect(app()->resolved(Catalogs::class))->toBeFalse()->and(app()->resolved(PanelResources::class))->toBeFalse();
});

it('serves two users from one worker, each what is theirs', function () {
    $worker = new OctaneWorker(app());
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $writer = User::query()->where('role', Role::Author)->firstOrFail();
    $admin->forceFill(['locale' => 'en'])->save();
    $writer->forceFill(['locale' => 'vi'])->save();
    $page = function (?User $user, string $path = '/admin/forge/posts') use ($worker): ?HalogenPage {
        return HalogenPage::read((string) $worker->serve(Request::create($path), $user === null ? null : function () use ($user): void {
            Auth::setUser($user);
            Session::put(SecondFactorSession::passed('web', $user));
        })->getContent());
    };
    $seen = fn (?HalogenPage $page): array => [data_get($page, 'props.panel.locale'), data_get($page, 'props.auth.user.name'), data_get($page, 'props.records.total')];
    $all = Post::query()->whereRelation('publication', 'slug', 'forge')->count();

    $first = $seen($page($admin));
    $second = $seen($page($writer));
    expect($first)->toBe(['en', "{$admin->name} (Admin)", $all])
        ->and($second)->toBe(['vi', $second[1], $writer->posts()->whereRelation('publication', 'slug', 'forge')->count()])
        ->and($seen($page($admin)))->toBe($first)
        ->and($worker->serve(Request::create('/admin/forge/posts'))->isRedirect())->toBeTrue()
        ->and($seen($page($writer)))->toBe($second);
});

it('releases the application of each request that a worker served', function (string $path) {
    $worker = new OctaneWorker(app());
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $path = str_replace('{post}', (string) Post::query()->whereRelation('publication', 'slug', 'forge')->latest('id')->firstOrFail()->id, $path);
    $serve = fn (): int => $worker->serve(Request::create($path), function () use ($admin): void {
        Auth::setUser($admin);
        Session::put(SecondFactorSession::passed('web', $admin));
    })->getStatusCode();
    expect($serve())->toBe(200)->and($serve())->toBe(200);

    $applications = [];
    Event::listen(function (RequestReceived $event) use (&$applications): void {
        $applications[] = WeakReference::create($event->sandbox);
    });
    // Laravel's URL generator and the one of its routes hold each other, with the request and its application.
    Event::listen(function (RequestTerminated $event): void {
        $event->sandbox->make(UrlGenerator::class)->setRequest($event->request);
    });
    gc_collect_cycles();
    gc_disable();
    try {
        array_map(fn () => $serve(), range(1, 4));
        // Octane's managers hold the last one until the next request.
        array_pop($applications);
        expect(array_map(fn (WeakReference $application): bool => $application->get() === null, $applications))->toBe([true, true, true]);
    } finally {
        gc_enable();
    }
    // None checks a value, since Laravel's `ClosureValidationRule` and its validator hold each other, with the application.
})->with(['/admin/forge/posts', '/admin/forge/posts/{post}/edit', '/admin/forge']);

it("renders each user's rows on the server from one worker, and none of a guest's", function () {
    config(['inertia.ssr.enabled' => true, 'inertia.ssr.ensure_bundle_exists' => false]);
    Http::fake(['127.0.0.1:13714/render' => fn (HttpRequest $request) => Http::response(['head' => [], 'body' => 'Rendered '.json_encode([data_get($request->data(), 'props.auth.user.name'), data_get($request->data(), 'props.records.total')])])]);
    $worker = new OctaneWorker(app());
    foreach ([Role::Admin, Role::Author, Role::Admin] as $role) {
        $user = User::query()->where('role', $role)->oldest('id')->firstOrFail();
        $total = $role === Role::Admin ? Post::query()->whereRelation('publication', 'slug', 'forge')->count() : $user->posts()->whereRelation('publication', 'slug', 'forge')->count();
        $html = (string) $worker->serve(Request::create('/admin/forge/posts'), function () use ($user): void {
            Auth::setUser($user);
            Session::put(SecondFactorSession::passed('web', $user));
        })->getContent();
        expect($html)->toContain('Rendered '.json_encode(["{$user->name} ({$role->label()})", $total]))
            ->and(str_contains($html, 'data-halogen-shell'))->toBeFalse()
            ->and(str_contains((string) $worker->serve(Request::create('/admin/login'))->getContent(), 'Rendered '))->toBeFalse();
    }
});

it('checks what the code declares under debug, whatever its user may see', function () {
    config(['app.debug' => true]);

    actingAs(User::query()->where('role', Role::Viewer)->firstOrFail())->get('/admin/forge')->assertOk();
});

it('holds the panel of a logged-in editor during a deploy', function () {
    // The file driver would take down the other parallel workers too.
    config(['app.maintenance.driver' => 'cache', 'app.maintenance.store' => 'array']);
    actAs(Role::Editor);
    artisan('down');
    try {
        get('/admin/forge/posts')->assertServiceUnavailable();
    } finally {
        artisan('up');
    }
    get('/admin/forge/posts')->assertOk();
});
