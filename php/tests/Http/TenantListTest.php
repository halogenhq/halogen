<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Table\Count;
use Halogen\Table\Group;
use Halogen\Table\QueryBuilder;
use Halogen\Table\RelationshipConstraint;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\ArticleResource;
use Halogen\Tests\Fixtures\Newsroom\StaffResource;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

/** @param bool $isOwned Whether a join table says which tenants an editor belongs to, or all of them share the staff. */
function shareStaff(bool $isOwned): void
{
    if ($isOwned) {
        app()->bind(StaffResource::class, fn () => new class extends StaffResource
        {
            public function isScopedToTenant(): bool
            {
                return true;
            }

            public function tenantOwnershipRelationship(Columns $editor): Relation
            {
                return $editor->publications;
            }
        });
    }
}

it("lists the open tenant's records alone, whatever the query asks", function (string $slug, string $query) {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    $kept = ['forge' => written($slug, $forge, $editor), 'anvil' => written($slug, $anvil, $editor)];

    foreach ($kept as $tenant => [$ids, $parent]) {
        $asked = strtr($query, ['{parent}' => $parent->id, '{editor}' => $editor->id]);
        $props = wire(propsOf(get("/newsroom/{$tenant}/{$slug}?{$asked}"), 'ResourcesIndexProps'));
        expect(data_get($props, 'records.data.*.id'))->toBe(str_contains($query, 'sort=-') ? array_reverse($ids) : $ids)
            ->and(data_get($props, 'records.total'))->toBe(2);
    }
})->with([
    'a search of a column' => ['articles', 'search=rust'],
    'a search of a related column' => ['articles', 'search=lovelace'],
    'a sort' => ['articles', 'search=rust&sort=title'],
    'a descending sort' => ['articles', 'search=rust&sort=-title'],
    'a sort by a related column' => ['articles', 'sort=author__name,title'],
    'a ternary filter' => ['articles', 'filter[featured]=1'],
    'a filter of a nullable column' => ['articles', 'filter[printed]=1'],
    'a filter of options' => ['articles', 'filter[section]=news'],
    'a filter of an enum' => ['articles', 'filter[status][]=draft&filter[status][]=published'],
    'a filter of what the tenant owns' => ['articles', 'filter[issue]={parent}'],
    'a filter of what the tenants share' => ['articles', 'filter[author]={editor}'],
    'a search of a simple resource' => ['tags', 'search=rust'],
    'a search of a related column of a simple resource' => ['tags', 'search=languages&filter[featured]=1'],
    'a sort of a simple resource' => ['tags', 'search=rust&sort=-name'],
    'a ternary filter of a simple resource' => ['tags', 'filter[featured]=1'],
    'a relationship filter of a simple resource' => ['tags', 'filter[parent]={parent}'],
]);

it("finds nothing by a key of another tenant's", function (string $slug, string $filter) {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    written($slug, $forge, $editor);
    [, $theirs] = written($slug, $anvil, $editor);

    expect(listed("/newsroom/forge/{$slug}?filter[{$filter}]={$theirs->id}"))->toBe([]);
})->with([['articles', 'issue'], ['tags', 'parent']]);

it('deletes in the open tenant alone', function (string $slug) {
    Schema::enableForeignKeyConstraints();
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [$own] = written($slug, $forge, $editor);
    [$theirs] = written($slug, $anvil, $editor);
    $texts = fn (int ...$ids): array => array_map(strval(...), array_values($ids));
    $left = fn (): array => DB::table($slug)->whereIn('id', [...$own, ...$theirs])->orderBy('id')->pluck('id')->all();
    $list = "/newsroom/forge/{$slug}?search=rust";
    $delete = fn (array $selection, string $query = '?search=rust') => from($list)
        ->post("/newsroom/forge/{$slug}/bulk-actions/delete{$query}", [...$selection, 'input' => []], ['X-Inertia' => 'true'])->assertStatus(302)->assertRedirect($list);

    $delete(['keys' => $texts(...$theirs)]);
    expect(toasted()['title'])->toBe('Deleted 0, skipped 2')->and($left())->toBe([...$own, ...$theirs]);

    $delete(['keys' => $texts($theirs[0], $own[0])]);
    expect(toasted()['title'])->toBe('Deleted 1, skipped 1')->and($left())->toBe([$own[1], ...$theirs]);

    // What another tenant's key leaves out is nothing of this one's.
    $delete(['all' => true, 'except' => $texts($theirs[0])]);
    expect(toasted()['title'])->toBe('Deleted 1')->and($left())->toBe($theirs);

    $delete(['all' => true], '');
    expect($left())->toBe($theirs);
})->with(['articles', 'tags']);

it("offers no record of another tenant's", function (string $slug, string $field, string $filter, string $name) {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [, $own] = written($slug, $forge, $editor);
    [, $theirs] = written($slug, $anvil, $editor);
    $option = ['label' => $name, 'value' => (string) $own->id];
    $fields = "/newsroom/forge/{$slug}/fields/{$field}/options";
    $filters = "/newsroom/forge/{$slug}/filters/{$filter}/options";

    foreach ([$fields, $filters] as $url) {
        getJson("{$url}?search={$name}")->assertOk()->assertExactJson([$option]);
        $offered = getJson($url)->assertOk()->collect()->pluck('value');
        expect($offered->intersect([$option['value'], (string) $theirs->id])->values()->all())->toBe([$option['value']]);
    }
    getJson("{$fields}?search={$name}&page=1")->assertJsonPath('data', [$option])->assertJsonPath('total', 1);
    getJson("{$fields}?search={$name}&page=2")->assertJsonPath('data', [])->assertJsonPath('total', 1);
    getJson("{$filters}?values[]={$theirs->id}")->assertExactJson([]);
    getJson("{$filters}?values[]={$theirs->id}&values[]={$own->id}")->assertExactJson([$option]);

    $props = wire(propsOf(get("/newsroom/forge/{$slug}"), 'ResourcesIndexProps'));
    $loaded = (array) data_get(filtersOf($props['filters']), "{$filter}.options");
    expect(array_intersect([$own->id, $theirs->id], array_keys($loaded)))->toBe([$own->id]);
})->with([['articles', 'issue_id', 'issue', 'Spring'], ['tags', 'parent_id', 'parent', 'Languages']]);

it("refuses a tag under another tenant's", function () {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [[$tag], $own] = written('tags', $forge, $editor);
    [, $theirs] = written('tags', $anvil, $editor);

    postJson('/newsroom/forge/tags', ['name' => 'New', 'parent_id' => $theirs->id])->assertStatus(422)->assertJsonValidationErrors(['parent_id']);
    patchJson("/newsroom/forge/tags/{$tag}", ['name' => 'New', 'parent_id' => $theirs->id])->assertStatus(422)->assertJsonValidationErrors(['parent_id']);
    postJson('/newsroom/forge/tags', ['name' => 'New', 'parent_id' => $own->id])->assertStatus(302);
    expect(Tag::query()->where('parent_id', $theirs->id)->count())->toBe(2);
});

it("answers a list's routes under the tenant's URL alone", function (string $slug, string $field, string $filter) {
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge));
    [$theirs] = written($slug, $anvil, $editor);

    foreach (['anvil/', 'nothing/', ''] as $tenant) {
        getJson("/newsroom/{$tenant}{$slug}/fields/{$field}/options")->assertNotFound();
        getJson("/newsroom/{$tenant}{$slug}/filters/{$filter}/options")->assertNotFound();
        expect(postJson("/newsroom/{$tenant}{$slug}/bulk-actions/delete", ['all' => true])->getStatusCode())->toBeIn([404, 405]);
    }
    expect(count($theirs))->toBe(($slug === 'tags' ? Tag::query()->whereNotNull('parent_id') : Article::query())->count());
})->with([['articles', 'issue_id', 'issue'], ['tags', 'parent_id', 'parent']]);

it("shows, counts and searches the open tenant's records alone in a list of records that several tenants reach", function (bool $isOwned) {
    shareStaff($isOwned);
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    written('articles', $forge, $editor);
    Article::query()->create(['issue_id' => issue($anvil, 'Autumn')->id, 'author_id' => $editor->id, 'title' => 'Embargoed']);

    foreach (['forge' => ['Rust one', 'Rust two'], 'anvil' => ['Embargoed']] as $tenant => $titles) {
        $rows = (array) data_get(wire(propsOf(get("/newsroom/{$tenant}/staff?sort=-articles_count"), 'ResourcesIndexProps')), 'records.data');
        expect(data_get($rows, '0.articles__title'))->toBe($titles)->and(data_get($rows, '0.articles_count'))->toBe(count($titles));
    }
    expect(listed('/newsroom/forge/staff?search=embargoed'))->toBe([])
        ->and(listed('/newsroom/anvil/staff?search=embargoed'))->toBe([$editor->id]);
})->with(['the staff that all share' => [false], 'the staff of a join table' => [true]]);

it("sorts by the totals of the open tenant's records alone", function (bool $isOwned) {
    shareStaff($isOwned);
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    [$ada, $grace] = [editor($forge, $anvil), editor($forge, $anvil)];
    actingAs($ada);
    foreach ([[$forge, $ada, 10], [$forge, $grace, 20], [$anvil, $ada, 90], [$anvil, $grace, 30]] as [$tenant, $editor, $position]) {
        Article::query()->create(['issue_id' => issue($tenant, 'Spring')->id, 'author_id' => $editor->id, 'title' => 'Rust', 'position' => $position]);
    }

    foreach (['forge' => [[$grace->id, 20], [$ada->id, 10]], 'anvil' => [[$ada->id, 90], [$grace->id, 30]]] as $tenant => $totals) {
        $rows = (array) data_get(wire(propsOf(get("/newsroom/{$tenant}/staff?sort=-articles_sum_position"), 'ResourcesIndexProps')), 'records.data');
        expect(array_map(fn (mixed $row): array => [data_get($row, 'id'), data_get($row, 'articles_sum_position')], $rows))->toBe($totals);
    }
})->with(['the staff that all share' => [false], 'the staff of a join table' => [true]]);

it("shows a related record of another tenant's as an empty cell, and neither finds, filters nor groups by it", function () {
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function isScopedToTenant(): bool
        {
            return false;
        }

        public function table(Columns $article): Table
        {
            return Table::make([
                TextColumn::make($article->title)->sortable()->summarize(Count::make()),
                TextColumn::relationship($article->issue->title)->searchable()->sortable(),
            ])->groups([Group::relationship($article->issue->title)])
                ->filters([QueryBuilder::make()->constraints([RelationshipConstraint::make($article->issue)])]);
        }
    });
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [$steel, $copper, $zinc] = [issue($forge, 'Steel'), issue($anvil, 'Copper'), issue($anvil, 'Zinc')];
    foreach (['A' => $steel, 'B' => $copper, 'C' => $zinc, 'D' => $steel] as $title => $issue) {
        Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => $title]);
    }
    $props = fn (string $query): array => wire(propsOf(get("/newsroom/forge/articles?{$query}"), 'ResourcesIndexProps'));
    $titles = fn (string $query): array => (array) data_get($props($query), 'records.data.*.title');
    $builder = fn (string $operator): string => "filter[builder][0][constraint]=issue&filter[builder][0][operator]={$operator}&sort=title";

    expect(data_get($props('sort=title'), 'records.data.*.issue__title'))->toBe(['Steel', null, null, 'Steel'])
        ->and($titles('search=steel&sort=title'))->toBe(['A', 'D'])
        ->and($titles('search=copper'))->toBe([])
        ->and($titles($builder('is_filled')))->toBe(['A', 'D'])
        ->and($titles($builder('is_filled.inverse')))->toBe(['B', 'C'])
        ->and($titles('sort=issue__title,-title'))->toBe(['D', 'A', 'C', 'B'])
        ->and($titles('group=issue__title&sort=title'))->toBe(['A', 'D', 'B', 'C']);
    $groups = (array) data_get($props('group=issue__title&sort=title'), 'groups');
    expect(array_map(fn (mixed $group): array => [data_get($group, 'key'), data_get($group, 'title'), data_get($group, 'count'), data_get($group, 'summaries.title.count')], $groups))
        ->toBe([[(string) $steel->id, 'Steel', 2, 2], [null, null, 2, 2]]);
});

it("finds and ranks in the palette by the open tenant's related records alone", function () {
    app()->bind(ArticleResource::class, fn () => new class extends ArticleResource
    {
        public function isScopedToTenant(): bool
        {
            return false;
        }

        public function globalSearch(Columns $article): GlobalSearch
        {
            return GlobalSearch::make([$article->title, $article->issue->title])->rankResults();
        }
    });
    [$forge, $anvil] = [publication('forge'), publication('anvil')];
    actingAs($editor = editor($forge, $anvil));
    [$steel, $nhom] = [issue($forge, 'Steel'), issue($anvil, 'Nhom')];
    foreach (['Anh' => $steel, 'Binh' => $nhom, 'Khanh' => $steel] as $title => $issue) {
        Article::query()->create(['issue_id' => $issue->id, 'author_id' => $editor->id, 'title' => $title]);
    }
    $found = fn (string $search): array => (array) data_get(getJson("/newsroom/forge/global-search?search={$search}")->assertOk()->json(), '*.results.*.title');

    // Binh's own issue begins with the first search.
    expect($found('nh'))->toBe(['Khanh', 'Binh', 'Anh'])
        ->and($found('nhom'))->toBe([])
        ->and($found('steel'))->toBe(['Khanh', 'Anh']);
});
