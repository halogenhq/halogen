<?php

declare(strict_types=1);

use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Events\RecordUpdated;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Http\RecordForm;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Admin\PostResource;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\Venue;
use Halogen\Tests\Fixtures\Newsroom\VenueResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Validation\ValidationException;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

function publication(string $slug): Publication
{
    return Publication::query()->forceCreate(['name' => 'The '.ucfirst($slug), 'slug' => $slug]);
}

function editor(Publication ...$publications): Editor
{
    $editor = Editor::query()->create(['name' => 'Ada Lovelace', 'email' => uniqid().'@example.com', 'password' => 'secret-password', 'role' => 'editor']);
    $editor->publications()->attach(array_map(fn (Publication $publication): int => $publication->id, $publications));

    return $editor;
}

function issue(Publication $publication, string $title): Issue
{
    return Issue::query()->create(['publication_id' => $publication->id, 'title' => $title]);
}

/**
 * @param  list<\Halogen\Resource<*>>  $resources
 * @param  class-string<Publication>|null  $tenants
 */
function faults(array $resources, ?string $tenants = Publication::class): string
{
    try {
        app(Declarations::class)->check($resources, $tenants === null ? null : Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk')->tenant($tenants)->definition());
    } catch (InvalidDeclarations $invalid) {
        return $invalid->getMessage();
    }

    return '';
}

/** @return list<mixed> */
function listed(string $url): array
{
    /** @var list<mixed> */
    return data_get(wire(propsOf(get($url), 'ResourcesIndexProps')), 'records.data.*.id');
}

it("leads from the panel's own path to the user's tenant", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    get('/newsroom/forge/issues')->assertRedirect('/newsroom/login');
    post('/newsroom/login', ['email' => $editor->email, 'password' => 'secret-password'])->assertRedirect('/newsroom/forge/issues');
    get('/newsroom')->assertRedirect('/newsroom/anvil');

    $props = wire(propsOf(get('/newsroom/forge'), 'DashboardProps'));
    expect(data_get($props, 'panel.path'))->toBe('/newsroom/forge')
        ->and(data_get($props, 'panel.tenant'))->toBe(['name' => 'The Forge', 'url' => '/newsroom/forge', 'menu' => []])
        ->and(data_get($props, 'panel.navigation.0.items.*.url'))->toBe(['/newsroom/forge/articles', '/newsroom/forge/issues', '/newsroom/forge/tags', '/newsroom/forge/venues', '/newsroom/forge/staff', '/newsroom/forge/series'])
        ->and(data_get($props, 'panel.creatableResources.*.url'))->toContain('/newsroom/forge/issues/create', '/newsroom/forge/tags?create=1')
        ->and(array_key_exists('tenants', $props))->toBeFalse();

    post('/newsroom/forge/logout')->assertRedirect('/newsroom/login');
    assertGuest();
});

it('tells a user of no tenant to wait for one', function () {
    actingAs(editor());

    expect(data_get(wire(pageOf(get('/newsroom')->assertForbidden())), 'props.error.message'))->toStartWith("You're not in a tenant yet.");
});

it("answers another's tenant as one that doesn't exist", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $issue = issue($anvil, 'Secret plans');
    actingAs(editor($forge));

    foreach (['', '/issues', '/issues/create', "/issues/{$issue->id}/edit", '/nowhere'] as $page) {
        $other = get("/newsroom/anvil{$page}")->assertNotFound();
        $none = get("/newsroom/nothing{$page}")->assertNotFound();
        $props = fn (string $html): string => (string) preg_replace(['/nonce="\w+"/', '/anvil|nothing/', '/"content" ?: ?"\w{40}"/', '/\w{40}/'], '', $html);
        expect($props((string) $other->getContent()))->toBe($props((string) $none->getContent()))
            ->and(str_contains((string) $other->getContent(), 'The Anvil'))->toBeFalse()
            ->and(data_get(wire(pageOf($other)), 'props.panel.tenant', false))->toBeNull()
            ->and(data_get(wire(pageOf($other)), 'props.panel.path'))->toBe('/newsroom');
    }
    postJson('/newsroom/anvil/issues', ['title' => 'Mine'])->assertNotFound();
    patchJson("/newsroom/anvil/issues/{$issue->id}", ['title' => 'Mine'])->assertNotFound();
    postJson("/newsroom/anvil/issues/{$issue->id}/actions/delete")->assertNotFound();
    expect(Issue::query()->pluck('title')->all())->toBe(['Secret plans']);
});

it("reaches the tenant's records alone, through each kind of ownership", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    [$own, $other] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    $articles = array_map(fn (Issue $issue): Article => Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Hello']), [$own, $other]);
    $venues = array_map(fn (string $name): Venue => Venue::query()->create(['name' => $name]), ['Shared', 'Theirs']);
    $venues[0]->publications()->attach([$forge->id, $anvil->id]);
    $venues[1]->publications()->attach($anvil->id);
    actingAs($editor);

    expect(listed('/newsroom/forge/issues'))->toBe([$own->id])
        ->and(listed('/newsroom/anvil/issues'))->toBe([$other->id])
        ->and(listed('/newsroom/forge/articles'))->toBe([$articles[0]->id])
        ->and(listed('/newsroom/forge/venues'))->toBe([$venues[0]->id])
        ->and(listed('/newsroom/anvil/venues'))->toBe([$venues[0]->id, $venues[1]->id])
        ->and(listed('/newsroom/forge/staff'))->toBe([$editor->id]);

    foreach (["issues/{$other->id}", "articles/{$articles[1]->id}", "venues/{$venues[1]->id}"] as $record) {
        get("/newsroom/forge/{$record}")->assertNotFound();
        get("/newsroom/forge/{$record}/edit")->assertNotFound();
        patchJson("/newsroom/forge/{$record}", ['title' => 'Taken', 'name' => 'Taken'])->assertNotFound();
        postJson("/newsroom/forge/{$record}/actions/delete")->assertNotFound();
    }
    expect($other->refresh()->title)->toBe('Autumn')->and(Article::query()->count())->toBe(2)->and(Venue::query()->count())->toBe(2);
    propsOf(get("/newsroom/anvil/issues/{$other->id}/edit"), 'ResourcesEditProps');
});

it('gives a new record to the tenant of the URL, whatever the request says', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs(editor($forge, $anvil));

    postJson('/newsroom/forge/issues', ['title' => 'Spring', 'publication_id' => $anvil->id, 'publication' => 'anvil'])->assertStatus(302);
    $issue = Issue::query()->sole();
    expect($issue->publication_id)->toBe($forge->id);
    patchJson("/newsroom/forge/issues/{$issue->id}", ['title' => 'Summer', 'publication_id' => $anvil->id])->assertStatus(302)->assertRedirect("/newsroom/forge/issues/{$issue->id}/edit");
    expect($issue->refresh()->publication_id)->toBe($forge->id)->and($issue->title)->toBe('Summer');

    postJson('/newsroom/forge/venues', ['name' => 'Hall', 'publications' => [$anvil->id]])->assertStatus(302);
    expect(Venue::query()->sole()->publications->modelKeys())->toBe([$forge->id]);
});

it("counts a record's saves where the resource names a column of them", function () {
    Event::fake([RecordUpdated::class]);
    $forge = publication('forge');
    actingAs(editor($forge));
    $url = '/newsroom/forge/issues/'.issue($forge, 'Spring')->id;
    $version = fn (): mixed => data_get(json_decode((string) json_encode(propsOf(get("{$url}/edit"), 'ResourcesEditProps')), true), 'record.version');

    expect($version())->toBe(0);
    patchJson($url, ['title' => 'Summer', 'version' => 0])->assertRedirect("{$url}/edit");
    expect($version())->toBe(1);
    from("{$url}/edit")->patch($url, ['title' => 'Late', 'version' => 0])->assertSessionHas('inertia.flash_data.conflict.theirs.title', 'Summer');
    patchJson($url, ['title' => 'Summer', 'version' => 1])->assertRedirect("{$url}/edit");
    expect($version())->toBe(2);
    Event::assertDispatchedTimes(RecordUpdated::class, 1);
    Event::assertDispatched(fn (RecordUpdated $event): bool => $event->changes['title'] === 'Summer' && ! isset($event->changes['revision']));
});

it("chooses no record of another tenant's", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    [$own, $other] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    $article = Article::query()->create(['issue_id' => $own->id, 'author_id' => $editor->id, 'title' => 'Hello']);
    actingAs($editor);

    postJson('/newsroom/forge/articles', ['title' => 'New', 'issue_id' => $other->id, 'author_id' => $editor->id])->assertStatus(422)->assertJsonValidationErrors(['issue_id']);
    patchJson("/newsroom/forge/articles/{$article->id}", ['issue_id' => $other->id])->assertStatus(422)->assertJsonValidationErrors(['issue_id']);
    postJson('/newsroom/forge/articles', ['title' => 'New', 'issue_id' => $own->id, 'author_id' => $editor->id])->assertStatus(302);
    expect(Article::query()->pluck('issue_id')->all())->toBe([$own->id, $own->id]);
});

it('rolls back a write whose record leaves the tenant', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    [$own, $other] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    $article = Article::query()->create(['issue_id' => $own->id, 'author_id' => $editor->id, 'title' => 'Hello']);
    $venue = Venue::query()->create(['name' => 'Hall']);
    $venue->publications()->attach($forge);
    actingAs($editor);
    Issue::saving(fn (Issue $issue) => $issue->publication_id = $anvil->id);
    Article::saving(fn (Article $article) => $article->issue_id = $other->id);
    Venue::saved(fn (Venue $venue) => $venue->publications()->detach());
    try {
        postJson('/newsroom/forge/issues', ['title' => 'New'])->assertForbidden();
        patchJson("/newsroom/forge/issues/{$own->id}", ['title' => 'New'])->assertForbidden();
        postJson('/newsroom/forge/articles', ['title' => 'New', 'issue_id' => $own->id, 'author_id' => $editor->id])->assertForbidden();
        patchJson("/newsroom/forge/articles/{$article->id}", ['title' => 'New'])->assertForbidden();
        patchJson("/newsroom/forge/venues/{$venue->id}", ['name' => 'New'])->assertForbidden();
    } finally {
        array_map(fn (string $model) => $model::flushEventListeners(), [Issue::class, Article::class, Venue::class]);
    }
    expect($own->refresh()->only('title', 'publication_id'))->toBe(['title' => 'Spring', 'publication_id' => $forge->id])
        ->and($article->refresh()->only('title', 'issue_id'))->toBe(['title' => 'Hello', 'issue_id' => $own->id])
        ->and($venue->refresh()->publications->modelKeys())->toBe([$forge->id]);
    assertDatabaseCount('issues', 2);
    assertDatabaseCount('articles', 1);
});

it("checks that a value is unique among the tenant's records alone", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    [$own, $other] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    foreach ([[$own, 'Ours'], [$other, 'Theirs']] as [$issue, $title]) {
        Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => $title]);
        Tag::query()->create(['publication_id' => $issue->publication_id, 'name' => $title]);
        Venue::query()->create(['name' => $title])->publications()->attach($issue->publication_id);
    }
    actingAs($editor);
    $write = fn (string $slug, string $value, string $record = '') => postJson("/newsroom/forge/{$slug}{$record}", [
        ...($record === '' ? [] : ['_method' => 'PATCH']), 'name' => $value, 'title' => $value, 'issue_id' => $own->id, 'author_id' => $editor->id,
    ]);

    foreach (['articles' => 'title', 'tags' => 'name', 'venues' => 'name'] as $slug => $field) {
        $write($slug, 'Ours')->assertStatus(422)->assertOnlyJsonValidationErrors([$field]);
        $write($slug, 'Theirs')->assertStatus(302);
        $write($slug, 'Ours', '/1')->assertStatus(302);
        $write($slug, 'Theirs', '/1')->assertStatus(422)->assertOnlyJsonValidationErrors([$field]);
    }

    // A record in the trash comes back with its value.
    Venue::query()->where('name', 'Ours')->sole()->delete();
    $write('venues', 'Ours')->assertStatus(422);
    Venue::query()->whereAttachedTo($anvil, 'publications')->sole()->delete();
    Venue::query()->where('name', 'Theirs')->sole()->update(['name' => 'Hall']);
    $write('venues', 'Theirs')->assertStatus(302);
});

it("lists the user's other tenants once the menu asks, on the page that each has too", function (string $page, string $component, string $there) {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    publication('gazette');
    issue($forge, 'Spring');
    actingAs(editor($forge, $anvil));

    get("/newsroom/forge{$page}", ['X-Inertia' => 'true', 'X-Inertia-Version' => version('newsroom'), 'X-Inertia-Partial-Component' => $component, 'X-Inertia-Partial-Data' => 'tenants'])
        ->assertOk()->assertJsonPath('props.tenants', [['name' => 'The Anvil', 'url' => "/newsroom/anvil{$there}"]]);
})->with([
    ['', 'Halogen/Dashboard', ''],
    ['/issues?page=2', 'Halogen/Resources/Index', '/issues'],
    ['/issues/create', 'Halogen/Resources/Create', '/issues/create'],
    ['/issues/1/edit', 'Halogen/Resources/Edit', '/issues'],
]);

it('reaches nothing where no tenant is known', function () {
    issue(publication('forge'), 'Spring');

    expect(new IssueResource()->scopedQuery()->count())->toBe(0)
        ->and(new ArticleResource()->scopedQuery()->count())->toBe(0)
        ->and(new StaffResource()->scopedQuery()->toRawSql())->toBe(Editor::query()->toRawSql())
        ->and(app(CurrentTenant::class)->get())->toBeNull();
});

it("keeps a resource's own condition from reaching past the tenant's", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    [$own] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    app()->bind(IssueResource::class, fn () => new class extends IssueResource
    {
        public function query(Builder $query): Builder
        {
            return $query->where('title', 'None')->orWhere('id', '>', 0);
        }
    });
    actingAs(editor($forge));

    expect(listed('/newsroom/forge/issues'))->toBe([$own->id]);
});

it("refuses resources that don't say whose their records are", function () {
    $shared = new class extends IssueResource
    {
        public function isScopedToTenant(): bool
        {
            return false;
        }
    };
    $looped = new class extends TagResource
    {
        public function tenantOwnershipRelationship(Columns $tag): Relation
        {
            return $tag->parent;
        }
    };
    $chosen = new class extends IssueResource
    {
        public function form(Columns $issue): Form
        {
            return Form::make([TextInput::make($issue->publication_id)]);
        }
    };

    expect(faults([new PostResource]))->toContain("it doesn't say whose its records are")
        ->and(faults([$shared]))->toContain('Keep one of the two')
        ->and(faults([new IssueResource, $shared]))->toContain('only one of them keeps to the tenant')
        ->and(faults([$looped]))->toContain('lead back to it')
        ->and(faults([$chosen]))->toContain("[publication_id] writes the record's tenant")
        ->and(faults([new IssueResource], null))->toContain('the panel has no tenants')
        ->and(faults([new ArticleResource, new StaffResource]))->toContain('no resource of the panel says which tenant owns a '.Issue::class)
        ->and(faults([new ArticleResource, new IssueResource]))->toContain('[author.name]: the panel has no resource of '.Editor::class)
        ->and(faults([new ArticleResource, new IssueResource, new StaffResource, new SeriesResource, new TagResource, new VenueResource]))->toBe('');
});

it('leaves a panel without tenants as it is', function () {
    $forge = publication('forge');
    actingAs(editor($forge));
    issue($forge, 'Spring');
    listed('/newsroom/forge/issues');
    postJson('/admin/posts', ['title' => 'Hello', 'author_id' => Editor::query()->sole()->id])->assertStatus(302);

    $props = wire(propsOf(get('/admin/posts'), 'ResourcesIndexProps'));
    expect(data_get($props, 'records.data'))->toHaveCount(1)->and(data_get($props, 'panel.path'))->toBe('/admin')
        ->and(array_key_exists('tenant', (array) $props['panel']))->toBeFalse();
});

it('boots with resources that do', function () {
    NewsroomTestCase::assertPanelBoots('newsroom');
});

it('refuses to page by cursor through related records that a scope may hide', function () {
    $wire = new /** @extends Halogen\Resource<Article> */ class extends Resource
    {
        protected string $model = Article::class;

        public function isScopedToTenant(): bool
        {
            return false;
        }

        public function form(Columns $article): Form
        {
            return Form::make([]);
        }

        public function table(Columns $article): Table
        {
            return Table::make([
                TextColumn::relationship($article->issue->title)->sortable(),
                TextColumn::relationship($article->author->name)->sortable(),
            ])->cursorPaginate();
        }
    };
    $resources = [$wire, new IssueResource, new StaffResource];
    $scopes = Model::getAllGlobalScopes();

    expect(faults($resources))->toContain('[issue__title] may hold null')
        ->and(str_contains(faults($resources), '[author__name]'))->toBeFalse();
    try {
        Editor::addGlobalScope('staff', fn (Builder $query) => $query->where('role', 'editor'));
        expect(faults($resources))->toContain('[author__name] may hold null');
    } finally {
        Model::setAllGlobalScopes($scopes);
    }
});

it("asks another model's records of the tenant alone", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    Venue::query()->create(['name' => 'Ours'])->publications()->attach($forge->id);
    Venue::query()->create(['name' => 'Theirs'])->publications()->attach($anvil->id);
    actingAs(editor($forge, $anvil));
    get('/newsroom/forge/venues')->assertOk();
    $refuses = function (string $rule, string $value): bool {
        $tags = new class($rule) extends TagResource
        {
            public function __construct(private string $rule) {}

            public function form(Columns $tag): Form
            {
                $venue = (new Columns(Venue::class))->name;

                return Form::make([$this->rule === 'uniqueIn' ? TextInput::make($tag->name)->uniqueIn($venue) : TextInput::make($tag->name)->existsIn($venue)]);
            }
        };
        try {
            app(RecordForm::class)->validate(['name' => $value], $tags, null);
        } catch (ValidationException) {
            return true;
        }

        return false;
    };

    expect([$refuses('uniqueIn', 'Ours'), $refuses('uniqueIn', 'Theirs'), $refuses('existsIn', 'Ours'), $refuses('existsIn', 'Theirs')])->toBe([true, false, false, true]);
});

it("asks an ability of the panel's access again once the tenant is known", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    Gate::define('open-admin', fn (): bool => app(CurrentTenant::class)->get()?->getAttribute('slug') !== 'anvil');
    actingAs(editor($forge, $anvil));
    $urls = fn (string $slug): mixed => data_get(get("/press/{$slug}/issues")->assertOk()->inertiaProps('panel.navigation'), '*.items.*.url');

    expect($urls('forge'))->toBe(['/desk', '/press/forge/issues', '/press/forge/press'])
        ->and($urls('anvil'))->toBeNull();
    get('/press/anvil/press/masthead')->assertForbidden();
});

it("opens a page and shows a sidebar in the URL's tenant", function () {
    config(['inertia.testing.ensure_pages_exist' => false]);
    [$forge, $anvil, $attic] = [publication('forge'), publication('anvil'), publication('attic')];
    actingAs(editor($forge, $anvil));
    $page = get('/press/anvil/press/masthead')->assertOk();

    expect($page->inertiaProps('props'))->toBe(['tenant' => $anvil->name, 'url' => 'http://localhost/press/anvil/press/masthead'])
        ->and(data_get($page->inertiaProps('panel.navigation'), '*.items.*.url'))->toBe(['/desk', '/press/anvil/issues', '/press/anvil/press'])
        ->and($page->inertiaProps('panel.navigation.1.label'))->toBe('Print');
    get('/press/anvil/press')->assertRedirect('/press/anvil/press/masthead');
    get("/press/{$attic->slug}/press/masthead")->assertNotFound();
});
