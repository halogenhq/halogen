<?php

declare(strict_types=1);

use Halogen\CurrentPanel;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\Http\Middleware\IdentifyTenant;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Schema\GlobalSearchResult;
use Halogen\Table\SelectColumn;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\Fixtures\Newsroom\Venue;
use Halogen\Tests\Fixtures\Newsroom\VenueResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\Route;
use PHPUnit\Framework\AssertionFailedError;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

it('reaches nothing of another tenant, by any entry point of a resource', function (bool $isOfBoth) {
    /** @var NewsroomTestCase $this */
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = $isOfBoth ? editor($forge, $anvil) : editor($forge);
    actingAs($editor);
    $issue = issue($anvil, 'Autumn');
    issue($forge, 'Spring');
    $venue = Venue::query()->create(['name' => 'Theirs']);
    $venue->publications()->attach($anvil);
    $panel = $this->panel('newsroom', $forge);

    $panel->resource(IssueResource::class)->assertTenantIsolation($issue);
    $panel->resource(ArticleResource::class)->assertTenantIsolation(Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Embargoed']));
    $panel->resource(TagResource::class)->assertTenantIsolation(Tag::query()->create(['publication_id' => $anvil->id, 'name' => 'Rust']));
    $panel->resource(VenueResource::class)->assertTenantIsolation($venue);
    $panel->resource(SeriesResource::class)->assertTenantIsolation(Series::query()->create(['publication_id' => $anvil->id, 'issue_id' => $issue->id, 'title' => 'Alpha']));
})->with(['a user of one' => false, 'a user of both' => true]);

it('reaches nothing of another tenant through what a list writes and opens', function () {
    /** @var NewsroomTestCase $this */
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([TextInputColumn::make($article->title), SelectColumn::relationship($article->issue->title)])
                ->defaultSort($article->position)->reorderable($article->position)->withoutPagination()->expand(Infolist::make([TextEntry::make($article->title)]))->lazyLoaded();
        }
    });
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    actingAs($editor);
    [$own, $theirs] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    $article = fn (Issue $issue, string $title): Article => Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => $title])->refresh();
    [$one, $two, $embargoed] = [$article($own, 'One'), $article($own, 'Two'), $article($theirs, 'Embargoed')];
    $articles = $this->panel('newsroom', $forge)->resource(ArticleResource::class);

    $articles->index()->assertCanSeeTableRecords($one, $two);
    $articles->assertTenantIsolation($embargoed);
    $this->panel('newsroom', $forge)->resource(IssueResource::class)->assertTenantIsolation($theirs);
    getJson('/newsroom/forge/articles/columns/issue_id/options')->assertOk()->assertJsonPath('data.*.value', [(string) $own->id]);
    $articles->updateColumn('issue_id', (string) $theirs->id, $one)->assertInvalid();
    $articles->reorder([$two, $one])->assertRedirect();
    postJson('/newsroom/forge/articles/reorderings', ['keys' => [(string) $one->id, (string) $two->id, (string) $embargoed->id]])->assertNotFound();
    expect($one->refresh()->issue_id)->toBe($own->id)->and($embargoed->refresh()->getAttribute('position'))->toBe(0)
        ->and(Article::query()->orderBy('position')->whereBelongsTo($own)->pluck('title')->all())->toBe(['Two', 'One']);
});

it("tells a resource that shows another tenant's record", function () {
    /** @var NewsroomTestCase $this */
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs(editor($forge, $anvil));

    expect(fn () => $this->panel('newsroom', $forge)->resource(IssueResource::class)->assertTenantIsolation(issue($forge, 'Spring')))
        ->toThrow(AssertionFailedError::class, 'should leave out the records');
});

it("tells a select of a polymorphic relation that offers another tenant's record", function () {
    /** @var NewsroomTestCase $this */
    app()->bind(VenueResource::class, fn () => new class extends VenueResource
    {
        public function isScopedToTenant(): bool
        {
            return false;
        }
    });
    $halls = new class extends VenueResource
    {
        public function slug(): string
        {
            return 'halls';
        }
    };
    tenantPanel(fn (Panel $panel) => $panel->resources([$halls::class]));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs(editor($forge));
    $venue = Venue::query()->create(['name' => 'Theirs']);
    $venue->publications()->attach($anvil);

    expect(fn () => $this->panel('desk', $forge)->resource($halls::class)->assertTenantIsolation($venue))
        ->toThrow(AssertionFailedError::class, 'offers a record of another tenant in [fields/lead_id] of [series]');
});

it('gives what a form saves to the tenant, and refuses the records of another', function () {
    /** @var NewsroomTestCase $this */
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    $editor = editor($forge, $anvil);
    actingAs($editor);
    [$own, $theirs] = [issue($forge, 'Spring'), issue($anvil, 'Autumn')];
    $panel = $this->panel('newsroom', $forge);

    $panel->resource(IssueResource::class)->assertTenantOwns(['title' => 'Summer', 'publication_id' => $anvil->id]);
    $panel->resource(ArticleResource::class)->assertTenantOwns(
        ['title' => 'Hello', 'issue_id' => $own->id, 'author_id' => $editor->id],
        refused: [['title' => 'Hello', 'issue_id' => $theirs->id, 'author_id' => $editor->id]],
    );
    expect(Issue::query()->whereBelongsTo($anvil, 'publication')->count())->toBe(1);
});

it("carries the panel and the tenant to the host's own queued jobs", function () {
    config(['queue.default' => 'database']);
    $forge = publication('forge');
    Route::middleware('halogen.newsroom')->get('/newsroom/{tenant}/report', function () {
        dispatch(function () {
            app()->instance('seen', [CurrentPanel::id(), CurrentPanel::is('admin'), app(CurrentTenant::class)->get()?->tenantName(), app(IssueResource::class)->scopedQuery()->pluck('title')->all()]);
        });
    })->middleware(IdentifyTenant::class);
    [$anvil] = [publication('anvil')];
    issue($forge, 'Spring');
    issue($anvil, 'Autumn');
    actingAs(editor($forge, $anvil));
    get('/newsroom/forge/report')->assertOk();

    app()->forgetInstance(PanelDefinition::class);
    Context::flush();
    app()->forgetScopedInstances();
    expect(CurrentPanel::id())->toBeNull()->and(app(CurrentTenant::class)->get())->toBeNull();
    app()->forgetScopedInstances();
    Artisan::call('queue:work', ['--once' => true]);
    /** @var list<mixed> $seen */
    $seen = app('seen');
    expect($seen)->toBe(['newsroom', false, 'The Forge', ['Spring']]);
});

it('runs code for a tenant, and forgets it', function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    issue($forge, 'Spring');
    issue($anvil, 'Autumn');
    $tenants = app(CurrentTenant::class);
    $titles = fn (): array => app(IssueResource::class)->scopedQuery()->pluck('title')->all();

    expect($tenants->run('newsroom', $forge, $titles))->toBe(['Spring'])
        ->and($tenants->run('newsroom', $anvil, fn (): array => [...$titles(), ...$tenants->run('newsroom', $forge, $titles), ...$titles()]))->toBe(['Autumn', 'Spring', 'Autumn'])
        ->and($titles())->toBe([])
        ->and($tenants->url($forge, panel: 'newsroom'))->toBe('http://localhost/newsroom/forge');
    expect(fn () => $tenants->run('admin', $forge, $titles))->toThrow(LogicException::class, "The [admin] panel's tenants are none");
    expect(fn () => $tenants->url($forge))->toThrow(LogicException::class, 'name the one that has the tenant');
});

it("tells a global search that finds another tenant's record", function (bool $isSimple) {
    /** @var NewsroomTestCase $this */
    $issues = new class extends IssueResource
    {
        public static bool $isSimple = false;

        public function isSimple(): bool
        {
            return self::$isSimple;
        }

        public function globalSearch(Columns $issue): GlobalSearch
        {
            return GlobalSearch::make([$issue->title]);
        }
    };
    $issues::$isSimple = $isSimple;
    app()->bind(IssueResource::class, fn () => $issues);
    $archive = new class implements GlobalSearchProvider
    {
        public static bool $isScoped;

        public function id(): string
        {
            return 'archive';
        }

        public function label(): string
        {
            return 'Archive';
        }

        public function results(string $search, Authenticatable $user): array
        {
            return array_values(Issue::query()->where('title', $search)->limit(self::$isScoped ? 0 : 1)->get()
                ->map(fn (Issue $issue): GlobalSearchResult => new GlobalSearchResult($issue->title, IssueResource::editUrl($issue)))->all());
        }
    };
    tenantPanel(fn (Panel $panel) => $panel->globalSearchProviders([$archive::class]));
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs(editor($forge));
    $issue = issue($anvil, 'Autumn');

    $issues = $this->panel('desk', $forge)->resource(IssueResource::class);

    $archive::$isScoped = true;
    $issues->assertTenantIsolation($issue);
    $archive::$isScoped = false;
    expect(fn () => $issues->assertTenantIsolation($issue))
        ->toThrow(AssertionFailedError::class, "finds the record [{$issue->id}] of another tenant in the global search");
})->with(['on a page of its own' => false, 'on the list' => true]);
