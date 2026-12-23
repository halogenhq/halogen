<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Newsroom\Article;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Issue;
use Halogen\Tests\Fixtures\Newsroom\Publication;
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

/**
 * Two records of the publication, of the values that every other publication's have too, and what both belong to.
 *
 * @return array{list<int>, Issue|Tag}
 */
function written(string $slug, Publication $publication, Editor $author): array
{
    if ($slug === 'tags') {
        $parent = Tag::query()->create(['publication_id' => $publication->id, 'name' => 'Languages']);
        $tags = array_map(fn (string $name): Tag => Tag::query()->create(['publication_id' => $publication->id, 'parent_id' => $parent->id, 'name' => $name, 'featured' => true]), ['Rust one', 'Rust two']);

        return [array_map(fn (Tag $tag): int => $tag->id, $tags), $parent];
    }
    $issue = issue($publication, 'Spring');
    $articles = array_map(fn (string $title): Article => Article::query()->create([
        'issue_id' => $issue->id, 'author_id' => $author->id, 'title' => $title, 'featured' => true, 'printed_at' => now(),
    ]), ['Rust one', 'Rust two']);

    return [array_map(fn (Article $article): int => $article->id, $articles), $issue];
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
    expect(toasted()['title'])->toBe('Deleted 0, skipped 2.')->and($left())->toBe([...$own, ...$theirs]);

    $delete(['keys' => $texts($theirs[0], $own[0])]);
    expect(toasted()['title'])->toBe('Deleted 1, skipped 1.')->and($left())->toBe([$own[1], ...$theirs]);

    // What another tenant's key leaves out is nothing of this one's.
    $delete(['all' => true, 'except' => $texts($theirs[0])]);
    expect(toasted()['title'])->toBe('Deleted 1.')->and($left())->toBe($theirs);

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

it("shows, counts and searches the open tenant's records alone in a list that the tenants share", function () {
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
});
