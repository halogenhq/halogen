<?php

declare(strict_types=1);

use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordUpdated;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TreeSelect;
use Halogen\Icons\IconDrawings;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Meetup;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Move;
use Halogen\Tests\Fixtures\Newsroom\MoveInput;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Newsroom\Room;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\Fixtures\Newsroom\Venue;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

/**
 * Two publications with a record of each model, and an editor of both.
 *
 * @return array{Room, Room, Editor}
 */
function newsrooms(string $role = 'editor'): array
{
    $publications = [publication('forge'), publication('anvil')];
    $editor = editor(...$publications);
    $editor->forceFill(['role' => $role])->save();
    $rooms = array_map(function (Publication $publication) use ($editor): Room {
        $name = $publication->slug;
        $issue = Issue::query()->create(['publication_id' => $publication->id, 'title' => "Spring {$name}"]);
        $venue = Venue::query()->create(['name' => "Hall {$name}"]);
        $venue->publications()->attach($publication);

        return new Room(
            publication: $publication,
            issue: $issue,
            tag: Tag::query()->create(['publication_id' => $publication->id, 'name' => "Rust {$name}"]),
            venue: $venue,
            article: Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => "Lead {$name}"]),
            series: Series::query()->create(['publication_id' => $publication->id, 'title' => "Series {$name}"]),
        );
    }, $publications);
    actingAs($editor);

    return [$rooms[0], $rooms[1], $editor];
}

/** @param array<string, mixed> $values */
function saves(Series $series, array $values): Series
{
    patchJson("/newsroom/forge/series/{$series->id}", ['title' => $series->title, ...$values])->assertStatus(302)->assertSessionHasNoErrors();

    return $series->refresh();
}

/**
 * @param  array<string, mixed>  $values
 * @param  list<string>  $fields
 */
function refuses(Series $series, array $values, array $fields): void
{
    $before = [$series->refresh()->getRawOriginal(), $series->tags()->allRelatedIds()->all()];
    patchJson("/newsroom/forge/series/{$series->id}", ['title' => $series->title, ...$values])->assertStatus(422)->assertOnlyJsonValidationErrors($fields);
    expect([$series->refresh()->getRawOriginal(), $series->tags()->allRelatedIds()->all()])->toBe($before);
}

/** @return array<string, mixed> */
function seriesPage(Series $series, string $tenant = 'forge'): array
{
    return wire(propsOf(get("/newsroom/{$tenant}/series/{$series->id}/edit"), 'ResourcesEditProps'));
}

/**
 * @param  array<string, array<string, mixed>>  $fields
 * @return list<string>
 */
function modals(array $fields, string $field): array
{
    return array_values(array_intersect(['createOptionForm', 'editOptionForm', 'tableSelect', 'typeModals'], array_keys($fields[$field])));
}

/** @return list<string> */
function offeredBy(string $url): array
{
    /** @var list<string> */
    return getJson($url)->assertOk()->collect()->pluck('value')->all();
}

/** @param list<Model> $records
 * @return list<string>
 */
function asKeys(array $records): array
{
    return array_map(function (Model $record): string {
        /** @var int $key */
        $key = $record->getKey();

        return (string) $key;
    }, $records);
}

/** @return TestResponse<Response> */
function chooses(string $method, string $url, mixed ...$values): TestResponse
{
    return from('/newsroom/forge/series/create')->call($method, $url, $values, server: ['HTTP_IF_MATCH' => '*', 'HTTP_X_INERTIA' => 'true', 'HTTP_X_INERTIA_VERSION' => version('newsroom')]);
}

it("offers no choice of another tenant's records", function (string $field, Closure $record, string $label) {
    /** @var Closure(Room): Model $record */
    [$forge, $anvil] = newsrooms();
    [[$own], [$theirs]] = [asKeys([$record($forge)]), asKeys([$record($anvil)])];
    $base = "/newsroom/forge/series/fields/{$field}";

    getJson($base)->assertOk()->assertJsonFragment(['label' => "{$label} forge", 'value' => $own])->assertJsonMissing(['label' => "{$label} anvil"]);
    getJson("{$base}".(str_contains($base, '?') ? '&' : '?').'search=anvil')->assertOk()->assertExactJson([]);
    expect(offeredBy(str_replace('/forge/', '/anvil/', $base)))->toBe([$theirs]);
})->with([
    'a relationship' => ['issue_id/options', fn (Room $room): Issue => $room->issue, 'Issue: Spring'],
    'a many-to-many relationship' => ['tags/options', fn (Room $room): Tag => $room->tag, 'Rust'],
    'a record of a type' => ['lead_id/options?parent='.urlencode(Venue::class), fn (Room $room): Venue => $room->venue, 'Hall'],
    'a record of a type that belongs to a tenant through its parent' => ['lead_id/options?parent='.urlencode(Article::class), fn (Room $room): Article => $room->article, 'Lead'],
]);

it('offers a tree of the open tenant, with what each record stands under', function () {
    [$forge, $anvil] = newsrooms();
    $child = Series::query()->create(['publication_id' => $forge->publication->id, 'title' => 'Zebra', 'parent_id' => $forge->series->id]);

    getJson('/newsroom/forge/series/fields/parent_id/options?page=1')->assertExactJson([
        ['label' => 'Series forge', 'value' => (string) $forge->series->id],
        ['label' => 'Zebra', 'value' => (string) $child->id, 'parent' => (string) $forge->series->id],
    ]);
    expect(offeredBy("/newsroom/forge/series/fields/parent_id/options?record={$forge->series->id}"))->toBe(asKeys([$child]))
        ->and(offeredBy('/newsroom/anvil/series/fields/parent_id/options'))->toBe(asKeys([$anvil->series]));
});

it('loads as many records as the limit of a list or a tree', function () {
    app()->bind(SeriesResource::class, fn () => new class extends SeriesResource
    {
        public function form(Columns $series): Form
        {
            return Form::make([
                TreeSelect::relationship($series->parent->title, $series->parent->parent_id)->nullable()->optionsLimit(2),
                CheckboxList::belongsToMany($series->editors->name)->optionsLimit(51),
            ]);
        }
    });
    [$forge] = newsrooms();
    foreach (range(1, 60) as $at) {
        Series::query()->create(['publication_id' => $forge->publication->id, 'title' => "Part {$at}"]);
        Editor::query()->forceCreate(['name' => "Editor {$at}", 'email' => "{$at}@example.com", 'password' => 'x', 'role' => 'editor'])->publications()->attach($forge->publication);
    }

    expect(offeredBy('/newsroom/forge/series/fields/parent_id/options'))->toHaveCount(2)
        ->and(offeredBy('/newsroom/forge/series/fields/editors/options'))->toHaveCount(51);
});

it('names a limit that loads nothing, or counts no related record', function () {
    $series = new Columns(Series::class);

    expect(TreeSelect::relationship($series->parent->title, $series->parent->parent_id)->optionsLimit(0)->problems())->toBe(['loads no options: give `optionsLimit()` one at least.'])
        ->and(CheckboxList::belongsToMany($series->editors->name)->optionsLimit(0)->problems())->toBe(['loads no options: give `optionsLimit()` one at least.'])
        ->and(CheckboxList::make((new Columns(Meetup::class))->rooms)->options([1 => 'First floor'])->optionsLimit(5)->problems())->toContain('shows no related record, which `optionsLimit()` counts: start it with `CheckboxList::belongsToMany()`.');
});

it("refuses another tenant's record in every field that chooses one", function () {
    [$forge, $anvil] = newsrooms();
    $series = $forge->series;

    refuses($series, ['issue_id' => $anvil->issue->id], ['issue_id']);
    refuses($series, ['parent_id' => $anvil->series->id], ['parent_id']);
    refuses($series, ['tags' => [(string) $forge->tag->id, (string) $anvil->tag->id]], ['tags']);
    refuses($series, ['lead_type' => Venue::class, 'lead_id' => $anvil->venue->id], ['lead_id']);
    refuses($series, ['lead_type' => Article::class, 'lead_id' => $anvil->article->id], ['lead_id']);
    postJson('/newsroom/forge/series', ['title' => 'New', 'tags' => [$anvil->tag->id], 'issue_id' => $anvil->issue->id])->assertOnlyJsonValidationErrors(['tags', 'issue_id']);
    expect(DB::table('series_tag')->count())->toBe(0);

    $saved = saves($series, ['issue_id' => $forge->issue->id, 'tags' => [(string) $forge->tag->id], 'lead_type' => Venue::class, 'lead_id' => (string) $forge->venue->id]);
    expect([$saved->issue_id, $saved->lead_type, $saved->lead_id, $saved->tags()->allRelatedIds()->all()])->toBe([$forge->issue->id, Venue::class, $forge->venue->id, [$forge->tag->id]]);
});

it('narrows the options and the writes by the query of the select, and never past the tenant', function () {
    [$forge, $anvil] = newsrooms();
    $issue = fn (Publication $of, string $title, ?string $note = null): Issue => Issue::query()->create(['publication_id' => $of->id, 'title' => $title, 'note' => $note]);
    $withdrawn = $issue($forge->publication, 'Withdrawn');
    $reopened = $issue($forge->publication, 'Withdrawn', 'reopened');
    // The query's `orWhere()` alone would let this one through.
    $theirs = $issue($anvil->publication, 'Withdrawn', 'reopened');

    expect(offeredBy('/newsroom/forge/series/fields/issue_id/options'))->toBe(asKeys([$forge->issue, $reopened]))
        ->and(offeredBy('/newsroom/forge/series/fields/issue_id/options?search=reopened'))->toBe(asKeys([$reopened]));
    getJson('/newsroom/forge/series/fields/issue_id/options?search=reopened&page=1')->assertJsonPath('total', 1)
        ->assertJsonPath('data.0', ['label' => 'Issue: Withdrawn', 'value' => (string) $reopened->id, 'description' => 'reopened']);
    foreach ([$withdrawn, $theirs] as $refused) {
        refuses($forge->series, ['issue_id' => $refused->id], ['issue_id']);
    }
    expect(saves($forge->series, ['issue_id' => $reopened->id])->issue_id)->toBe($reopened->id);
});

it('answers for the field of the page that asks, of two on one column', function () {
    app()->bind(SeriesResource::class, fn () => new class extends SeriesResource
    {
        public function form(Columns $series): Form
        {
            return Form::make([
                Select::relationship($series->issue->title)->nullable()->queryUsing(fn (Builder $issues): Builder => $issues->where('title', 'Next'))->tableSelect()->hiddenOn(Operation::Edit),
                Select::relationship($series->issue->title)->nullable()->queryUsing(fn (Builder $issues): Builder => $issues->where('title', 'Last'))->tableSelect()->hiddenOn(Operation::Create),
                Select::make($series->city)->nullable()->options(['hanoi' => 'Hanoi'])->hiddenOn(Operation::Edit),
                Select::make($series->city)->nullable()->searchResultsUsing(fn (string $search): array => self::CITIES)->hiddenOn(Operation::Create),
            ]);
        }
    });
    [$forge] = newsrooms();
    [$next, $last] = array_map(fn (string $title): Issue => Issue::query()->create(['publication_id' => $forge->publication->id, 'title' => $title]), ['Next', 'Last']);
    $fields = '/newsroom/forge/series/fields';
    $record = "record={$forge->series->id}";

    expect(offeredBy("{$fields}/issue_id/options"))->toBe(asKeys([$next]))
        ->and(offeredBy("{$fields}/issue_id/options?{$record}"))->toBe(asKeys([$last]));
    getJson("{$fields}/issue_id/table")->assertJsonPath('options.*.value', asKeys([$next]));
    getJson("{$fields}/issue_id/table?{$record}")->assertJsonPath('options.*.value', asKeys([$last]));
    // The create page's field has no options, so the other answers for both pages.
    expect(offeredBy("{$fields}/city/options"))->toBe(['hanoi', 'hue', 'oslo'])
        ->and(offeredBy("{$fields}/city/options?{$record}"))->toBe(['hanoi', 'hue', 'oslo']);
});

it("searches the select that an action's modal shows, of two on one column", function () {
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([TextColumn::make($article->title)])->recordActions([Move::using(function (Definition $action): Definition {
                $searches = fn (Select $number, string $label): Select => $number->searchResultsUsing(fn (string $search): array => [7 => $label])->optionLabelsUsing(fn (array $numbers): array => [7 => $label]);

                return $action->schema(MoveInput::class, fn (Columns $input): array => [
                    $searches(Select::make($input->number), 'Hidden')->hiddenOn(Operation::Create),
                    $searches(Select::make($input->number), 'Shown')->hiddenOn(Operation::Edit),
                ]);
            })]);
        }
    });
    [$forge] = newsrooms();

    getJson("/newsroom/forge/articles/{$forge->article->id}/actions/move/fields/number/options")->assertOk()->assertExactJson([['value' => '7', 'label' => 'Shown']]);
});

it("labels the choice that an action's modal starts with", function () {
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function table(Columns $article): Table
        {
            return Table::make([TextColumn::make($article->title)])->recordActions([Move::using(fn (Definition $action): Definition => $action->schema(MoveInput::class, fn (Columns $input): array => [
                Select::make($input->number)->searchResultsUsing(fn (string $search): array => [7 => 'July'])->optionLabelsUsing(fn (array $numbers): array => [7 => 'July'])->defaultUsing(fn (): int => 7),
            ]))]);
        }
    });
    newsrooms();

    expect(get('/newsroom/forge/articles')->assertOk()->inertiaProps('resource.table.recordActions.0.optionLabels'))->toBe(['number' => 'July']);
});

it("labels what a page starts with by the page's own field, of two on one column", function () {
    app()->bind(SeriesResource::class, fn () => new class extends SeriesResource
    {
        public function form(Columns $series): Form
        {
            $beat = fn (string $label): Select => Select::make($series->beat)->nullable()->searchResultsUsing(fn (string $search): array => ['local' => $label])->optionLabelsUsing(fn (array $beats): array => ['local' => $label]);

            return Form::make([
                $beat('Local, in print')->hiddenOn(Operation::Create),
                $beat('Local, in draft')->default('local')->hiddenOn(Operation::Edit),
            ]);
        }
    });
    [$forge] = newsrooms();
    $forge->series->forceFill(['beat' => 'local'])->save();

    expect(data_get(seriesPage($forge->series), 'optionLabels'))->toBe(['beat' => 'Local, in print'])
        ->and(data_get(wire(propsOf(get('/newsroom/forge/series/create'), 'ResourcesCreateProps')), 'optionLabels'))->toBe(['beat' => 'Local, in draft']);
});

it('links what the page sends, with the values of the join table, and tells of the change', function () {
    Event::fake([RecordUpdated::class, RecordCreated::class]);
    [$forge, , $editor] = newsrooms();
    $series = $forge->series;
    $tag = Tag::query()->create(['publication_id' => $forge->publication->id, 'name' => 'Async']);
    $series->tags()->attach($forge->tag);

    $version = data_get(seriesPage($series), 'record.$version');
    saves($series, ['tags' => [(string) $tag->id, (string) $forge->tag->id, (string) $tag->id], 'editors' => [$editor->id]]);
    expect(DB::table('series_tag')->orderBy('tag_id')->get()->map(fn (stdClass $row): array => (array) $row)->all())->toEqual([
        ['series_id' => $series->id, 'tag_id' => $forge->tag->id, 'source' => 'panel'],
        ['series_id' => $series->id, 'tag_id' => $tag->id, 'source' => 'panel'],
    ])->and($series->editors()->allRelatedIds()->all())->toBe([$editor->id]);
    Event::assertDispatched(fn (RecordUpdated $event): bool => array_intersect_key($event->changes, ['tags' => 1, 'editors' => 1]) === ['tags' => asKeys([$tag, $forge->tag]), 'editors' => asKeys([$editor])]);

    $page = seriesPage($series);
    expect(data_get($page, 'record.tags'))->toBe(asKeys([$forge->tag, $tag]))
        ->and(data_get($page, 'optionLabels.tags.*.label'))->toBe(['Rust forge', 'Async'])
        ->and(data_get($page, 'record.$version'))->not->toBe($version);

    // A save that changes the links alone moved the version.
    from("/newsroom/forge/series/{$series->id}/edit")->patch("/newsroom/forge/series/{$series->id}", ['title' => $series->title, 'tags' => []], ['X-Inertia' => 'true', 'If-Match' => $version])
        ->assertStatus(303)->assertSessionHas('inertia.flash_data.conflict.theirs.tags', asKeys([$forge->tag, $tag]));
    expect($series->tags()->count())->toBe(2);

    saves($series, ['title' => 'Renamed']);
    expect($series->tags()->count())->toBe(2);
    saves($series, ['tags' => []]);
    expect($series->tags()->count())->toBe(0);

    postJson('/newsroom/forge/series', ['title' => 'New', 'tags' => [$tag->id]])->assertStatus(302);
    expect(Series::query()->latest('id')->firstOrFail()->tags()->allRelatedIds()->all())->toBe([$tag->id]);
    Event::assertDispatched(fn (RecordCreated $event): bool => $event->changes['tags'] === asKeys([$tag]) && $event->changes['editors'] === []);
});

it('keeps a linked record that the user cannot list, while the page sends it back', function () {
    [$forge, $anvil] = newsrooms();
    $series = $forge->series;
    $series->tags()->attach([$forge->tag->id, $anvil->tag->id]);

    $page = seriesPage($series);
    expect(data_get($page, 'record.tags'))->toBe(asKeys([$forge->tag, $anvil->tag]))
        ->and(data_get($page, 'optionLabels.tags'))->toBe([['label' => 'Rust forge', 'value' => (string) $forge->tag->id]])
        ->and(json_encode($page))->not->toContain('Rust anvil');

    saves($series, ['tags' => asKeys([$anvil->tag])]);
    expect($series->tags()->allRelatedIds()->all())->toBe([$anvil->tag->id]);
    saves($series, ['tags' => asKeys([$forge->tag])]);
    expect($series->tags()->allRelatedIds()->all())->toBe([$forge->tag->id]);
    // Once unlinked, it's a choice that the user can't make.
    refuses($series, ['tags' => asKeys([$forge->tag, $anvil->tag])], ['tags']);
});

it('refuses what is no list of keys', function (mixed $tags) {
    [$forge] = newsrooms();
    refuses($forge->series, ['tags' => $tags], ['tags']);
    refuses($forge->series, ['editors' => $tags], ['editors']);
})->with([
    'text' => ['1'],
    'a text in the list' => [['1 or 1=1']],
    'a list in the list' => [[['1']]],
    'a boolean in the list' => [[true]],
    'an object' => [['id' => '1']],
    'too many' => [array_map(strval(...), range(1, 501))],
]);

it('refuses a list for the key of one record', function (string $field) {
    [$forge] = newsrooms();
    $key = $field === 'parent_id' ? $forge->series->id : $forge->issue->id;
    refuses($forge->series, [$field => [(string) $key]], [$field]);
})->with(['issue_id', 'parent_id']);

it('keeps the record of a relationship that left the reach of the user, without its name', function () {
    [$forge, $anvil] = newsrooms();
    $series = $forge->series;
    $series->forceFill(['issue_id' => $anvil->issue->id, 'parent_id' => $anvil->series->id, 'lead_type' => Venue::class, 'lead_id' => $anvil->venue->id])->save();

    $page = seriesPage($series);
    expect(data_get($page, 'record.issue_id'))->toBe($anvil->issue->id)->and(json_encode($page['optionLabels']))->toBe('[]');
    expect(json_encode($page))->not->toContain('Spring anvil', 'Hall anvil');
    saves($series, ['title' => 'Kept', 'issue_id' => $anvil->issue->id, 'parent_id' => $anvil->series->id, 'lead_type' => Venue::class, 'lead_id' => $anvil->venue->id]);
    expect($series->title)->toBe('Kept');
    // The same key under another type is another record.
    refuses($series, ['lead_type' => Article::class, 'lead_id' => $anvil->venue->id], ['lead_id']);
    refuses($series, ['lead_type' => Article::class], ['lead_id']);
});

it('offers and labels nothing to a user who may not list the related records', function () {
    [$forge] = newsrooms('stringer');
    $series = $forge->series;
    $series->forceFill(['issue_id' => $forge->issue->id, 'lead_type' => Venue::class, 'lead_id' => $forge->venue->id])->save();
    $series->tags()->attach($forge->tag);

    foreach (['issue_id/options', 'tags/options', 'tags/options?page=1', 'issue_id/table', 'tags/option-form', "issue_id/option-form/{$forge->issue->id}", 'lead_id/options?parent='.urlencode(Venue::class), 'lead_id/option-form?parent='.urlencode(Venue::class)] as $url) {
        getJson("/newsroom/forge/series/fields/{$url}")->assertForbidden();
    }
    $page = seriesPage($series);
    $fields = shownFields(data_get($page, 'resource.form.components'));
    expect($page['optionLabels'])->toBe([])->and(modals($fields, 'issue_id'))->toBe([])->and(modals($fields, 'tags'))->toBe([])->and(modals($fields, 'lead_id'))->toBe([]);
    refuses($series, ['tags' => asKeys([$forge->tag, Tag::query()->create(['publication_id' => $forge->publication->id, 'name' => 'New'])])], ['tags']);
    saves($series, ['title' => 'Kept', 'tags' => asKeys([$forge->tag]), 'issue_id' => $forge->issue->id]);
});

it('opens to the user what the related resource lets them do', function () {
    [$forge] = newsrooms('proofreader');
    $fields = shownFields(data_get(seriesPage($forge->series), 'resource.form.components'));
    expect(modals($fields, 'issue_id'))->toBe(['editOptionForm', 'tableSelect'])->and(modals($fields, 'tags'))->toBe(['tableSelect'])
        ->and(data_get($fields, 'lead_id.typeModals'))->toEqual([Article::class => ['tableSelect' => true], Venue::class => ['editOptionForm' => true]]);

    getJson('/newsroom/forge/series/fields/issue_id/option-form')->assertForbidden();
    postJson('/newsroom/forge/series/fields/issue_id/option-form', ['title' => 'New'])->assertForbidden();
    getJson("/newsroom/forge/series/fields/issue_id/option-form/{$forge->issue->id}")->assertForbidden();
    patchJson("/newsroom/forge/series/fields/issue_id/option-form/{$forge->issue->id}", ['title' => 'New'])->assertForbidden();
    expect(Issue::query()->pluck('title')->all())->toBe(['Spring forge', 'Spring anvil']);
});

it('opens nothing from a field that the user does not see, or that opens nothing', function () {
    [$forge] = newsrooms('intern');
    foreach (['options', 'table', 'option-form', "option-form/{$forge->issue->id}"] as $path) {
        getJson("/newsroom/forge/series/fields/issue_id/{$path}")->assertForbidden();
    }
    postJson('/newsroom/forge/series/fields/issue_id/option-form', ['title' => 'New'])->assertForbidden();
    foreach (['parent_id/table', 'desk/table', 'tags/option-form/1', 'editors/option-form', 'tags/table?parent=x', 'lead_id/table', 'lead_id/table?parent='.urlencode(Venue::class), 'lead_id/table?parent='.urlencode(Tag::class)] as $url) {
        getJson("/newsroom/forge/series/fields/{$url}")->assertForbidden();
    }
    getJson('/newsroom/forge/series/fields/nothing/table')->assertNotFound();
    getJson('/newsroom/forge/series/fields/title/options')->assertNotFound();
    getJson('/newsroom/anvil2/series/fields/tags/options')->assertNotFound();
});

it("creates a related record in the open tenant, by its own resource's fields", function () {
    Event::fake([RecordCreated::class]);
    [$forge, $anvil] = newsrooms();
    $form = wire((object) getJson('/newsroom/forge/series/fields/issue_id/option-form')->assertOk()->json());
    expect($form)->toMatchArray(['heading' => 'Create issue', 'resource' => 'issues', 'resourceUrl' => '/newsroom/forge/issues', 'optionLabels' => []])
        ->and(array_key_exists('record', $form))->toBeFalse()
        // The select's shorter form names the note without the ability that the resource's own asks for.
        ->and(data_get($form, 'form.components.*.name'))->toBe(['title']);

    chooses('POST', '/newsroom/forge/series/fields/issue_id/option-form', title: 'Autumn', note: 'secret', publication_id: $anvil->publication->id)
        ->assertStatus(302)->assertRedirect('/newsroom/forge/series/create');
    $issue = Issue::query()->where('title', 'Autumn')->sole();
    expect([$issue->publication_id, $issue->note])->toBe([$forge->publication->id, null])
        ->and(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Issue: Autumn', 'value' => (string) $issue->id]);
    Event::assertDispatched(fn (RecordCreated $event): bool => $event->record->is($issue));

    postJson('/newsroom/forge/series/fields/issue_id/option-form', ['title' => ''])->assertOnlyJsonValidationErrors(['title']);
    postJson('/newsroom/forge/series/fields/issue_id/option-form', ['title' => 'x'], ['Precognition' => 'true'])->assertNoContent();
    chooses('POST', '/newsroom/forge/series/fields/lead_id/option-form?parent='.urlencode(Venue::class), name: 'Garage')->assertStatus(302);
    $venue = Venue::query()->where('name', 'Garage')->sole();
    expect($venue->publications()->allRelatedIds()->all())->toBe([$forge->publication->id])->and(Issue::query()->count())->toBe(3)
        ->and(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Garage', 'value' => (string) $venue->id]);
});

it("edits the chosen record, and none of another tenant's", function () {
    [$forge, $anvil] = newsrooms();
    $forge->issue->update(['note' => 'secret']);
    $url = '/newsroom/forge/series/fields/issue_id/option-form';

    $form = wire((object) getJson("{$url}/{$forge->issue->id}")->assertOk()->json());
    expect($form)->toMatchArray(['heading' => 'Edit issue', 'recordKey' => (string) $forge->issue->id, 'record' => ['id' => $forge->issue->id, 'title' => 'Spring forge', '$version' => etag($forge->issue, 0)]]);

    chooses('PATCH', "{$url}/{$forge->issue->id}", title: 'Summer', note: 'changed')->assertStatus(303)->assertRedirect('/newsroom/forge/series/create');
    expect($forge->issue->refresh()->only(['title', 'note']))->toBe(['title' => 'Summer', 'note' => 'secret'])
        ->and(Session::get('inertia.flash_data.option'))->toBe(['label' => 'Issue: Summer', 'value' => (string) $forge->issue->id, 'description' => 'secret']);
    patchJson("{$url}/{$forge->issue->id}", ['title' => ''], ['If-Match' => etag($forge->issue, 0)])->assertRedirect()->assertInertiaFlash('conflict.theirs.title', 'Summer')->assertInertiaFlash('conflict.version', etag($forge->issue, 1));
    Session::forget('inertia.flash_data');

    foreach ([$anvil->issue->id, 999, 'x'] as $key) {
        getJson("{$url}/{$key}")->assertNotFound();
        patchJson("{$url}/{$key}", ['title' => 'Taken'])->assertNotFound();
    }
    expect($anvil->issue->refresh()->title)->toBe('Spring anvil')->and($forge->issue->refresh()->title)->toBe('Summer');
});

it("lists what the select offers in the related resource's table, with nothing that changes it", function () {
    [$forge, $anvil] = newsrooms();
    Issue::query()->create(['publication_id' => $forge->publication->id, 'title' => 'Withdrawn']);

    $table = wire((object) getJson('/newsroom/forge/series/fields/issue_id/table')->assertOk()->json());
    expect(data_get($table, 'records.data.*.id'))->toBe([$forge->issue->id])
        ->and($table['options'])->toBe([['label' => 'Issue: Spring forge', 'value' => (string) $forge->issue->id]])
        ->and(data_get($table, 'resource.form.components'))->toBe([])
        ->and(array_map(fn (string $actions) => data_get($table, "resource.table.{$actions}"), ['recordActions', 'toolbarActions', 'headerActions']))->toBe([[], [], []]);

    $leads = '/newsroom/forge/series/fields/lead_id/table?parent='.urlencode(Article::class);
    getJson("{$leads}&search=lead")->assertJsonPath('records.total', 1)->assertJsonPath('options.0.value', (string) $forge->article->id)->assertJsonPath('query.search', 'lead');
    getJson("{$leads}&search=anvil")->assertJsonPath('records.total', 0)->assertJsonPath('options', []);
    getJson('/newsroom/anvil/series/fields/tags/table')->assertJsonPath('options.*.value', asKeys([$anvil->tag]));
});

it('takes only the declared types of a lead, with a record of the type', function () {
    [$forge] = newsrooms();
    $series = $forge->series;

    foreach (['', '?parent=', '?parent='.urlencode(Tag::class), '?parent[]=', '?parent[][x]=1'] as $query) {
        getJson("/newsroom/forge/series/fields/lead_id/options{$query}")->assertOk()->assertExactJson([]);
    }
    refuses($series, ['lead_type' => Tag::class, 'lead_id' => $forge->tag->id], ['lead_type']);
    refuses($series, ['lead_type' => Venue::class], ['lead_id']);
    refuses($series, ['lead_type' => Venue::class, 'lead_id' => null], ['lead_id']);
    refuses($series, ['lead_id' => $forge->venue->id], ['lead_type', 'lead_id']);
    refuses($series, ['lead_type' => [Venue::class], 'lead_id' => $forge->venue->id], ['lead_type']);

    saves($series, ['lead_type' => Venue::class, 'lead_id' => (string) $forge->venue->id]);
    expect(data_get(seriesPage($series), 'optionLabels.lead_id'))->toBe('Hall forge');
    saves($series, ['lead_type' => null, 'lead_id' => null]);
    expect([$series->lead_type, $series->lead_id])->toBe([null, null]);
});

it('lets no record stand under itself, past what the user reaches too', function () {
    [$forge, $anvil] = newsrooms();
    $under = fn (Publication $of, Series $parent): Series => Series::query()->create(['publication_id' => $of->id, 'title' => 'Under', 'parent_id' => $parent->id]);
    $middle = $under($anvil->publication, $forge->series);
    $last = $under($forge->publication, $middle);

    refuses($forge->series, ['parent_id' => $forge->series->id], ['parent_id']);
    refuses($forge->series, ['parent_id' => $last->id], ['parent_id']);
    expect(saves($last, ['parent_id' => $forge->series->id])->parent_id)->toBe($forge->series->id)
        ->and(saves($last, ['parent_id' => null])->parent_id)->toBeNull()
        ->and(saves($forge->series, ['parent_id' => $last->id])->parent_id)->toBe($last->id);
});

it('offers what the other field allows, and writes nothing else', function () {
    [$forge] = newsrooms();
    $series = $forge->series;
    getJson('/newsroom/forge/series/fields/beat/options?parent=culture')->assertExactJson([['label' => 'Film', 'value' => 'film'], ['label' => 'Music', 'value' => 'music']]);
    getJson('/newsroom/forge/series/fields/beat/options?parent[]=news')->assertJsonPath('0.value', 'local');
    foreach (['', '?parent=', '?parent=sport'] as $query) {
        getJson("/newsroom/forge/series/fields/beat/options{$query}")->assertExactJson([]);
    }

    refuses($series, ['beat' => 'film'], ['beat']);
    expect(saves($series, ['beat' => 'local'])->beat)->toBe('local');
    refuses($series, ['desk' => 'culture'], ['beat']);
    expect(saves($series, ['desk' => 'culture', 'beat' => 'film'])->beat)->toBe('film');
    // An option that has gone since stays while neither field changes.
    $series->forceFill(['beat' => 'opera'])->save();
    expect(saves($series, ['desk' => 'culture', 'beat' => 'opera'])->beat)->toBe('opera');
    refuses($series, ['beat' => ['film']], ['beat']);
    postJson('/newsroom/forge/series', ['title' => 'New', 'beat' => 'film'])->assertOnlyJsonValidationErrors(['beat']);
});

it('finds options as the user types, and writes only a value that it labels', function () {
    [$forge] = newsrooms();
    getJson('/newsroom/forge/series/fields/city/options?search=h')->assertExactJson([['label' => 'Hanoi', 'value' => 'hanoi'], ['label' => 'Hue', 'value' => 'hue']]);
    getJson('/newsroom/forge/series/fields/city/options?values[]=oslo&values[]=nowhere')->assertExactJson([['label' => 'Oslo', 'value' => 'oslo']]);
    expect(offeredBy('/newsroom/forge/series/fields/city/options'))->toHaveCount(3);

    refuses($forge->series, ['city' => 'nowhere'], ['city']);
    saves($forge->series, ['city' => 'hue']);
    expect(data_get(seriesPage($forge->series), 'optionLabels.city'))->toBe('Hue');
});

it('finds icons by name, a page at a time', function () {
    [$forge] = newsrooms();
    $url = '/newsroom/forge/series/fields/icon/options';
    getJson("{$url}?search=graduation")->assertJsonPath('icons', ['graduation-cap'])->assertJsonPath('total', 1);
    getJson("{$url}?search=no-icon-has-this-name")->assertExactJson(['icons' => [], 'iconNodes' => [], 'total' => 0]);
    getJson("{$url}?page=9223372036854775807")->assertJsonPath('icons', []);
    expect(collect([...(array) getJson($url)->json('icons'), ...(array) getJson("{$url}?page=2")->json('icons')])->unique())->toHaveCount(240);

    refuses($forge->series, ['icon' => 'no-icon-has-this-name'], ['icon']);
    saves($forge->series, ['icon' => 'graduation-cap']);
    expect(data_get(seriesPage($forge->series), 'record.icon'))->toBe('graduation-cap');
});

it('draws the icons that it finds, and the one that the form holds', function () {
    [$forge] = newsrooms();
    /** @var array<string, mixed> $lucide */
    $lucide = json_decode((string) file_get_contents(IconDrawings::FILE), true);
    getJson('/newsroom/forge/series/fields/icon/options?search=graduation')->assertJsonPath('iconNodes', ['graduation-cap' => $lucide['graduation-cap']]);
    saves($forge->series, ['icon' => 'radio']);
    expect(data_get(seriesPage($forge->series), 'optionLabels.icon'))->toEqual(['radio' => $lucide['radio']]);
})->skip(! is_file(IconDrawings::FILE), 'CI writes the copy of the drawings.');

it('finds the icons that an answer names without their drawings', function () {
    expect(IconDrawings::undrawn(json_decode(<<<'JSON'
        {
            "table": {"resource": {"icon": "users", "iconNodes": {"users": []}}, "recordIconNodes": {"pin": []}},
            "cells": [{"icon": "pin"}, {"icon": "scan-eye"}],
            "optionLabels": {"icon": {"mic": []}, "author": "Mia"},
            "record": {"icon": "mic", "nextIcon": "a word"},
            "icons": {"draft": "pencil"}
        }
        JSON)))->toBe(['pencil', 'scan-eye']);
})->skip(! is_file(IconDrawings::FILE), 'CI writes the copy of the drawings.');
