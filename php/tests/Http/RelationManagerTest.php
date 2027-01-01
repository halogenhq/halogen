<?php

declare(strict_types=1);

use Halogen\Action\BulkAction;
use Halogen\Action\CreateAction;
use Halogen\Action\Definition;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Events\ActionRan;
use Halogen\Events\RecordCreated;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Panel;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\TagResource;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Gate;
use Illuminate\Testing\TestResponse;

use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\postJson;
use function Pest\Laravel\withHeaders;

uses(NewsroomTestCase::class);

/** @extends RelationManager<Issue, Series> */
class OpenSeries extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->series;
    }

    public function isReadOnly(): bool
    {
        return false;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->title)->required()]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->title)])->recordActions([EditAction::make()])->toolbarActions([CloseSeries::class, DeleteBulkAction::make()]);
    }

    public function headerActions(Columns $columns): array
    {
        return [CreateAction::make()];
    }
}

/** @extends BulkAction<Series> */
class CloseSeries extends BulkAction
{
    public function definition(Definition $action): Definition
    {
        return $action->requiresVersion()->visibleUsing(fn (Series $series): bool => $series->title !== 'Closed');
    }

    public function ability(): string
    {
        return 'update';
    }

    public function handle(Series $series): void
    {
        $series->update(['title' => 'Closed']);
    }
}

/** Anyone reads an issue, and nobody changes it. */
class OpenIssuePolicy
{
    public function viewAny(): bool
    {
        return true;
    }

    public function view(): bool
    {
        return true;
    }

    public function update(): bool
    {
        return false;
    }
}

class OpenIssueResource extends IssueResource
{
    public function slug(): string
    {
        return 'open-issues';
    }

    public function relationManagers(): array
    {
        return [OpenSeries::class];
    }
}

it('shows the related records on the pages of their owner', function () {
    [$issue, $theirs] = twoIssues();
    $one = series($issue, 'Alpha');
    series($issue, 'Beta');
    series($theirs, 'Elsewhere');
    $url = "/newsroom/forge/issues/{$issue->id}/edit";
    $props = wire(propsOf(get($url), 'ResourcesEditProps'));

    expect($props['relationManagers'])->toBe([['label' => 'Series', 'name' => 'series']])
        ->and($props)->not->toHaveKey('relationManager:series')
        ->and(data_get(pageOf(get($url)), 'deferredProps'))->toEqual((object) ['default' => ['relationManagerBadges']]);

    $table = manager("{$url}?relation=series", 'series');
    expect(data_get($table, 'records.data.*.title'))->toBe(['Alpha'])
        ->and(data_get($table, 'records.next_page_url'))->toContain('relation=series')->toContain('series%5Bpage%5D=2')
        ->and(data_get($table, 'resource.table.headerActions.*.name'))->toBe(['create', 'associate'])
        ->and(data_get($table, 'resource.table.headerActions.1.schema.0.name'))->toBe('records')
        ->and(array_keys((array) data_get($table, "recordActions.{$one->id}")))->toBe(['view', 'edit', 'dissociate'])
        ->and(data_get($table, "recordActions.{$one->id}.edit"))->toBe([])
        ->and(data_get(manager("{$url}?relation=series&series[page]=2", 'series'), 'records.data.*.title'))->toBe(['Beta'])
        ->and(data_get(manager("{$url}?relation=series&series[search]=bet&search=none", 'series'), 'records.data.*.title'))->toBe(['Beta']);

    $view = manager("/newsroom/forge/issues/{$issue->id}?relation=series", 'series', 'View');
    expect(data_get($view, 'resource.table.headerActions'))->toBe([])->and(data_get($view, 'resource.table.toolbarActions'))->toBe([])
        ->and(data_get($view, 'resource.table.recordActions.*.name'))->toBe(['view']);
});

it('writes from the View page of an owner that the user may only view, once a manager says that it does more than read', function () {
    tenantPanel(fn (Panel $panel) => $panel->resources([OpenIssueResource::class]));
    Gate::policy(Issue::class, OpenIssuePolicy::class);
    [$issue] = twoIssues();
    $one = series($issue, 'Alpha');
    $url = "/desk/forge/open-issues/{$issue->id}";

    $table = manager("{$url}?relation=series", 'series', 'View');
    expect(data_get($table, 'resource.table.headerActions.*.name'))->toBe(['create'])
        ->and(array_keys((array) data_get($table, "recordActions.{$one->id}")))->toBe(['edit']);

    from($url)->patchJson("{$url}/relations/series/{$one->id}", ['title' => 'Omega'], ['Accept' => 'text/html'])->assertRedirect($url);
    from($url)->postJson("{$url}/relations/series", ['title' => 'Beta'], ['Accept' => 'text/html'])->assertRedirect($url);
    expect($issue->series()->orderBy('id')->pluck('title')->all())->toBe(['Omega', 'Beta']);

    get("{$url}/edit")->assertForbidden();
});

it('versions the records that a bulk action which compares versions may run on', function () {
    tenantPanel(fn (Panel $panel) => $panel->resources([OpenIssueResource::class]));
    [$issue] = twoIssues();
    [$open, $closed] = [series($issue, 'Alpha'), series($issue, 'Closed')];

    $table = manager("/desk/forge/open-issues/{$issue->id}?relation=series", 'series', 'View');
    expect(data_get($table, 'bulkActions'))->toBe([$open->id => ['close-series', 'delete'], $closed->id => ['delete']])
        ->and(array_keys((array) data_get($table, 'recordVersions')))->toBe([$open->id]);
});

it('counts the badges apart from the page', function () {
    [$issue] = twoIssues();
    series($issue, 'Alpha');

    withHeaders(['X-Inertia' => 'true', 'X-Inertia-Version' => version('newsroom'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Edit', 'X-Inertia-Partial-Data' => 'relationManagerBadges'])
        ->get("/newsroom/forge/issues/{$issue->id}/edit")->assertOk()->assertJsonPath('props.relationManagerBadges.series.label', '1');
});

it('reports a badge that fails and leaves it out', function () {
    Exceptions::fake();
    [$issue] = twoIssues();
    Series::addGlobalScope('down', fn () => throw new RuntimeException('The series are down.'));

    withHeaders(['X-Inertia' => 'true', 'X-Inertia-Version' => version('newsroom'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/Edit', 'X-Inertia-Partial-Data' => 'relationManagerBadges'])
        ->get("/newsroom/forge/issues/{$issue->id}/edit")->assertOk()->assertJsonPath('props.relationManagerBadges', []);
    Exceptions::assertReported(RuntimeException::class);
})->after(fn () => Series::clearBootedModels());

it('finds the owner through its own scope and policy first', function () {
    [$issue, $theirs, $editor] = twoIssues();
    $own = series($issue, 'Alpha');
    $their = series($theirs, 'Elsewhere');
    $paths = fn (Issue $owner, Series $series): array => [
        ['get', "issues/{$owner->id}/relations/series/{$series->id}"], ['patch', "issues/{$owner->id}/relations/series/{$series->id}"],
        ['post', "issues/{$owner->id}/relations/series"], ['post', "issues/{$owner->id}/relations/series/{$series->id}/actions/dissociate"],
        ['post', "issues/{$owner->id}/relations/series/actions/associate"], ['get', "issues/{$owner->id}/relations/series/actions/associate/fields/records/options"],
        ['post', "issues/{$owner->id}/relations/series/bulk-actions/dissociate"], ['post', "issues/{$owner->id}/relations/series/form-state"],
    ];
    foreach ($paths($theirs, $their) as [$method, $path]) {
        relate($path, ['title' => 'Taken', 'keys' => [(string) $their->id], 'records' => [(string) $own->id]], $method)->assertNotFound();
    }
    relate("issues/{$issue->id}/relations/unknown")->assertNotFound();

    getJson("/newsroom/forge/issues/{$issue->id}/relations/series/{$own->id}?operation=view")->assertOk()->assertJsonPath('record.title', 'Alpha');

    $editor->update(['role' => 'proofreader']);
    foreach ($paths($issue, $own) as [$method, $path]) {
        $answer = relate($path, ['title' => 'Taken', 'keys' => [(string) $own->id], 'records' => [(string) $own->id]], $method);
        expect($answer->getStatusCode())->toBeIn([302, 403]);
    }
    expect($own->refresh()->only('title', 'issue_id'))->toBe(['title' => 'Alpha', 'issue_id' => $issue->id])
        ->and($their->refresh()->only('title', 'issue_id'))->toBe(['title' => 'Elsewhere', 'issue_id' => $theirs->id])->and(Series::query()->count())->toBe(2);
});

it('writes to the related records alone', function () {
    Event::fake([RecordCreated::class]);
    [$issue, $theirs, , $forge] = twoIssues();
    $other = series(issue($forge, 'Autumn'), 'Of another issue');

    relate("issues/{$issue->id}/relations/series", ['title' => ''])->assertSessionHasErrors(['title']);
    relate("issues/{$issue->id}/relations/series", ['title' => 'Alpha', 'issue_id' => $theirs->id, 'publication_id' => $theirs->publication_id])->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('Created');
    $made = Series::query()->where('title', 'Alpha')->sole();
    expect($made->only('issue_id', 'publication_id'))->toBe(['issue_id' => $issue->id, 'publication_id' => $forge->id]);
    Event::assertDispatched(RecordCreated::class, fn (RecordCreated $event): bool => $event->resource === SeriesResource::class);

    getJson("/newsroom/forge/issues/{$issue->id}/relations/series/{$made->id}")->assertOk()->assertHeader('Cache-Control', 'no-store, private')->assertJsonPath('record.title', 'Alpha');
    relate("issues/{$issue->id}/relations/series/{$made->id}", ['title' => 'Omega'], 'patch')->assertRedirect('/newsroom/forge/issues');
    expect($made->refresh()->title)->toBe('Omega');

    getJson("/newsroom/forge/issues/{$issue->id}/relations/series/{$other->id}")->assertNotFound();
    relate("issues/{$issue->id}/relations/series/{$other->id}", ['title' => 'Taken'], 'patch')->assertNotFound();
    relate("issues/{$issue->id}/relations/series/{$other->id}/actions/dissociate")->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('The record no longer exists, so nothing was saved');
    relate("issues/{$issue->id}/relations/series/bulk-actions/dissociate", ['keys' => [(string) $other->id]]);
    expect($other->refresh()->only('title', 'issue_id'))->toBe(['title' => 'Of another issue', 'issue_id' => $other->issue_id])->and($other->issue_id)->not->toBeNull();
});

it('runs no action that the manager leaves out', function () {
    [$issue] = twoIssues();
    $series = series($issue, 'Alpha', ['desk' => 'culture']);

    foreach (['delete', 'detach', 'replicate'] as $action) {
        relate("issues/{$issue->id}/relations/series/{$series->id}/actions/{$action}")->assertNotFound();
    }
    foreach (['attach', 'create'] as $action) {
        relate("issues/{$issue->id}/relations/series/actions/{$action}")->assertNotFound();
    }
    relate("issues/{$issue->id}/relations/series/{$series->id}/actions/dissociate")->assertRedirect('/newsroom/forge/issues');
    expect($series->refresh()->issue_id)->toBe($issue->id);
});

it('associates the records that the user may change, all or none', function () {
    [$issue, $theirs, , $forge] = twoIssues();
    $autumn = issue($forge, 'Autumn');
    $free = Series::query()->create(['publication_id' => $forge->id, 'title' => 'Free']);
    [$moved, $sealed, $their, $own] = [series($autumn, 'Moved'), series($autumn, 'Sealed', ['desk' => 'sealed']), series($theirs, 'Elsewhere'), series($issue, 'Own')];
    $associate = fn (Series ...$series): TestResponse => relate("issues/{$issue->id}/relations/series/actions/associate", ['records' => array_map(fn (Series $one): string => (string) $one->id, array_values($series))]);

    // The host's `orWhere()` offers neither another tenant's nor what the issue has.
    expect(getJson("/newsroom/forge/issues/{$issue->id}/relations/series/actions/associate/fields/records/options")->assertOk()->json('*.label'))->toBe(['Free', 'Moved', 'Sealed']);
    foreach ([[$their], [$own], [$free, $their]] as $chosen) {
        $associate(...$chosen)->assertSessionHasErrors(['records' => 'The selected record is invalid.']);
    }
    $associate()->assertSessionHasErrors(['records']);
    $associate($free, $sealed)->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['status'])->toBe('danger');
    expect($free->refresh()->issue_id)->toBeNull()->and($their->refresh()->issue_id)->toBe($theirs->id)->and($sealed->refresh()->issue_id)->toBe($autumn->id);

    Event::fake([ActionRan::class]);
    $associate($free, $moved)->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('Added')->and(Series::query()->where('issue_id', $issue->id)->count())->toBe(3);
    Event::assertDispatchedTimes(ActionRan::class, 2);

    relate("issues/{$issue->id}/relations/series/{$free->id}/actions/dissociate")->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('Removed')->and($free->refresh()->issue_id)->toBeNull();
    $sealed->update(['issue_id' => $issue->id]);
    relate("issues/{$issue->id}/relations/series/bulk-actions/dissociate", ['all' => true])->assertRedirect('/newsroom/forge/issues');
    expect(Series::query()->where('issue_id', $issue->id)->pluck('title')->all())->toBe(['Sealed']);
});

it('attaches and detaches through the join table', function () {
    [$issue, $theirs, , $forge] = twoIssues();
    $series = series($issue, 'Alpha');
    $tag = fn (string $name, int $publication): Tag => Tag::query()->create(['name' => $name, 'publication_id' => $publication]);
    [$rust, $go, $their] = [$tag('Rust', $forge->id), $tag('Go', $forge->id), $tag('Zig', $theirs->publication_id)];
    $attach = fn (string $source, Tag ...$tags): TestResponse => relate("series/{$series->id}/relations/tags/actions/attach", ['source' => $source, 'series_id' => 9, 'records' => array_map(fn (Tag $one): string => (string) $one->id, array_values($tags))]);
    $rows = fn (): array => DB::table('series_tag')->orderBy('tag_id')->get()->map(fn (object $row): array => (array) $row)->all();

    $attach('', $rust)->assertSessionHasErrors(['source']);
    $attach('desk', $rust, $their)->assertSessionHasErrors(['records']);
    expect($rows())->toBe([]);
    $attach('desk', $rust, $go)->assertRedirect('/newsroom/forge/issues');
    expect($rows())->toEqual([['series_id' => $series->id, 'tag_id' => $rust->id, 'source' => 'desk'], ['series_id' => $series->id, 'tag_id' => $go->id, 'source' => 'desk']]);
    $attach('desk', $rust)->assertSessionHasErrors(['records']);

    $url = "/newsroom/forge/series/{$series->id}/edit";
    expect(data_get(wire(propsOf(get($url), 'ResourcesEditProps')), 'relationManagers'))->toBe([['label' => 'Filed under', 'name' => 'filed-under', 'managers' => [['label' => 'Tags', 'name' => 'tags']]]]);
    $table = manager("{$url}?relation=filed-under", 'tags');
    expect(data_get($table, 'records.data.*.source'))->toBe(['desk', 'desk'])
        ->and(data_get($table, 'resource.table.headerActions.1.schema.*.name'))->toBe(['records', 'source']);

    getJson("/newsroom/forge/series/{$series->id}/relations/tags/{$their->id}")->assertNotFound();
    relate("series/{$series->id}/relations/tags/{$their->id}/actions/detach")->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('The record no longer exists, so nothing was saved');
    relate("series/{$series->id}/relations/tags/{$rust->id}/actions/detach")->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('Removed')->and(array_column($rows(), 'tag_id'))->toBe([$go->id])->and($rust->refresh()->exists)->toBeTrue();
    relate("series/{$series->id}/relations/tags/bulk-actions/detach", ['keys' => [(string) $go->id, (string) $their->id]]);
    expect($rows())->toBe([]);

    relate("series/{$series->id}/relations/tags", ['name' => 'PHP'])->assertRedirect('/newsroom/forge/issues');
    expect(Tag::query()->where('name', 'PHP')->sole()->publication_id)->toBe($forge->id)->and($rows())->toHaveCount(1);
});

it('links the record that takes the place of a new one, once, and none of another tenant', function () {
    [$issue, $theirs, , $forge] = twoIssues();
    $series = series($issue, 'Alpha');
    $rust = Tag::query()->create(['name' => 'rust-lang', 'publication_id' => $forge->id]);
    Tag::query()->create(['name' => 'zig-lang', 'publication_id' => $theirs->publication_id]);
    Event::fake([RecordCreated::class]);

    relate("series/{$series->id}/relations/tags", ['name' => 'Rust Lang'])->assertRedirect('/newsroom/forge/issues');
    relate("series/{$series->id}/relations/tags", ['name' => 'Rust Lang'])->assertRedirect('/newsroom/forge/issues');
    postJson("/newsroom/forge/series/{$series->id}/relations/tags", ['name' => 'Zig Lang'])->assertForbidden();

    expect(DB::table('series_tag')->pluck('tag_id')->all())->toBe([$rust->id])->and(Tag::query()->count())->toBe(2);
    Event::assertNotDispatched(RecordCreated::class);
});

it('edits the row of the join table beside the related record', function () {
    [$issue, , , $forge] = twoIssues();
    [$alpha, $beta] = [series($issue, 'Alpha'), series($issue, 'Beta')];
    $tag = Tag::query()->create(['name' => 'Rust', 'publication_id' => $forge->id]);
    foreach ([$alpha, $beta] as $series) {
        DB::table('series_tag')->insert(['series_id' => $series->id, 'tag_id' => $tag->id, 'source' => 'desk']);
    }
    $path = "series/{$alpha->id}/relations/tags/{$tag->id}";
    $sources = fn (): array => DB::table('series_tag')->orderBy('series_id')->pluck('source')->all();
    $save = fn (mixed $row, string $name = 'Rust', string $version = '*'): TestResponse => relate($path, ['name' => $name, 'join_row' => $row], 'patch', $version);

    $components = data_get(manager("/newsroom/forge/series/{$alpha->id}/edit?relation=filed-under", 'tags'), 'resource.form.components');
    expect(data_get($components, '1.relationship.name'))->toBe('join_row')->and(data_get($components, '1.children.*.name'))->toBe(['source']);
    $shown = getJson("/newsroom/forge/{$path}")->assertOk()->assertJsonPath('record.join_row', ['source' => 'desk']);

    $save(['source' => ''])->assertSessionHasErrors(['join_row.source']);
    $save(['source' => 'reader', 'series_id' => $beta->id, 'tag_id' => 99])->assertRedirect('/newsroom/forge/issues')->assertSessionHasNoErrors();
    expect($sources())->toBe(['reader', 'desk']);

    $version = $shown->json('record.$version');
    assert(is_string($version));
    $save(['source' => 'late'], version: $version)->assertSessionHas('inertia.flash_data.conflict.theirs.join_row.source', 'reader');
    $save(null, 'Rust lang')->assertSessionHasNoErrors();
    expect($sources())->toBe(['reader', 'desk'])->and($tag->refresh()->name)->toBe('Rust lang');
});

it('picks from the table of the related resource', function () {
    [$issue, , , $forge] = twoIssues();
    $series = series($issue, 'Alpha');
    Tag::query()->create(['name' => 'Rust', 'publication_id' => $forge->id]);

    getJson("/newsroom/forge/series/{$series->id}/relations/tags/actions/attach/fields/records/table")->assertOk()
        ->assertJsonPath('options.0.label', 'Rust')->assertJsonPath('resource.table.recordActions', [])->assertJsonPath('resource.slug', app(TagResource::class)->slug());
    getJson("/newsroom/forge/issues/{$issue->id}/relations/series/actions/associate/fields/records/table")->assertNotFound();
});

it('gives a manager a page of its own', function () {
    [$issue, $theirs, $editor] = twoIssues();
    $article = Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => 'Rust one']);
    $other = Article::query()->create(['issue_id' => $theirs->id, 'author_id' => $editor->id, 'title' => 'Rust two']);
    $url = "/newsroom/forge/issues/{$issue->id}/articles";
    $props = wire(propsOf(get($url), 'ResourcesRelatedProps'));

    expect($props['title'])->toBe('Articles')->and($props['record'])->toEqual(['id' => $issue->id, 'title' => 'Spring'])
        ->and(data_get($props, 'breadcrumbs.*.title'))->toBe(['Issues', 'Spring', 'Articles'])
        ->and(array_column(array_filter((array) $props['subNavigation'], fn (mixed $item): bool => (bool) data_get($item, 'isActive')), 'url'))->toBe([$url])
        ->and(data_get($props, 'relationManager:articles.records.data.*.title'))->toBe(['Rust one'])
        ->and(data_get($props, 'relationManager:articles.records.data.0.$cells.author__name.url'))->toBe("http://localhost/newsroom/forge/staff/{$editor->id}/edit");

    get("/newsroom/forge/issues/{$theirs->id}/articles")->assertNotFound();
    relate("issues/{$issue->id}/relations/articles/{$other->id}/actions/move", ['number' => $issue->id])->assertNotFound();
    // An action of the host's that takes the record out of the relation still keeps it in the tenant.
    relate("issues/{$issue->id}/relations/articles/{$article->id}/actions/move", ['number' => $theirs->id])->assertForbidden();
    expect($article->refresh()->issue_id)->toBe($issue->id);

    $issue->update(['note' => 'embargoed']);
    get($url)->assertNotFound();
    relate("issues/{$issue->id}/relations/articles/{$article->id}/actions/delete")->assertNotFound();
    expect(data_get(wire(propsOf(get("/newsroom/forge/issues/{$issue->id}"), 'ResourcesViewProps')), 'subNavigation.*.url'))->not->toContain($url);

    $issue->update(['note' => null]);
    $editor->update(['role' => 'stringer']);
    get($url)->assertForbidden();
});

it('asks the owner and the record again on the rows that it locks', function () {
    [$issue, , $editor, $forge] = twoIssues();
    $series = series($issue, 'Alpha');
    $autumn = issue($forge, 'Autumn');
    // Between the check and the lock, another request moves the record away.
    [$isFirst, $level] = [true, DB::transactionLevel()];
    DB::listen(function () use (&$isFirst, $level, $series, $autumn): void {
        if ($isFirst && DB::transactionLevel() > $level) {
            $isFirst = false;
            DB::table('series')->where('id', $series->id)->update(['issue_id' => $autumn->id]);
        }
    });

    relate("issues/{$issue->id}/relations/series/{$series->id}/actions/dissociate")->assertRedirect('/newsroom/forge/issues');
    expect(toasted()['title'])->toBe('The record no longer exists, so nothing was saved');
    expect($isFirst)->toBeFalse()->and($series->refresh()->issue_id)->not->toBeNull();
});

it('keeps the link that a field of the related resource locks', function () {
    [$issue] = twoIssues('intern');
    $series = series($issue, 'Alpha');

    // An intern sees no issue on the form of a series.
    relate("issues/{$issue->id}/relations/series/{$series->id}/actions/dissociate")->assertRedirect('/newsroom/forge/issues');
    relate("issues/{$issue->id}/relations/series/actions/associate", ['records' => [(string) $series->id]])->assertRedirect('/newsroom/forge/issues');
    expect($series->refresh()->issue_id)->toBe($issue->id);
});
