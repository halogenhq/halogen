<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Panel;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Tests\Fixtures\Newsroom\Series;
use Halogen\Tests\Fixtures\Newsroom\SeriesTags;
use Halogen\Tests\Fixtures\Newsroom\Tag;
use Halogen\Tests\NewsroomTestCase;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\postJson;

uses(NewsroomTestCase::class);

/** @return array{Series, list<Tag>} */
function seriesWithTags(): array
{
    tenantPanel(fn (Panel $panel) => $panel->activityLog()->activityLogPageFor('open-admin'));
    [$issue, , , $forge] = twoIssues();

    return [series($issue, 'Alpha'), array_map(fn (string $name): Tag => Tag::query()->create(['name' => $name, 'publication_id' => $forge->id]), ['Rust', 'Go', 'PHP'])];
}

/** @param array<string, mixed> $input */
function tagged(Series $series, string $path, array $input = []): void
{
    postJson("/desk/forge/series/{$series->id}/relations/tags/{$path}", $input, ['Accept' => 'text/html'])->assertRedirect()->assertSessionHasNoErrors();
}

/** @return list<string> */
function idsOf(Tag ...$tags): array
{
    return array_map(fn (Tag $tag): string => (string) $tag->id, array_values($tags));
}

/** @return list<list<array<string, mixed>>> The changes of each entry of a series, the newest first. */
function linksOf(Series $series): array
{
    /** @var list<list<array<string, mixed>>> */
    return data_get(activity(['filter' => ['resource' => ['series'], 'record_key' => $series->id]], 'desk/forge'), 'records.data.*.entry.changes');
}

it('tells the owner\'s history what its relation manager attached and detached', function () {
    [$series, [$rust, $go, $php]] = seriesWithTags();
    tagged($series, 'actions/attach', ['source' => 'desk', 'records' => idsOf($rust, $go, $php)]);
    tagged($series, "{$rust->id}/actions/detach");
    tagged($series, 'bulk-actions/detach', ['keys' => idsOf($go, $php)]);

    $named = fn (Tag ...$tags): array => ['relationManager:tags' => array_map(fn (Tag $tag): array => ['label' => $tag->name, 'value' => (string) $tag->id], array_values($tags))];
    $change = fn (array $old, array $new, array $labels): array => ['field' => 'relationManager:tags', 'label' => 'Tags', 'new' => $new, 'old' => $old, 'optionLabels' => $labels];
    expect(linksOf($series))->toEqual([
        [$change(idsOf($go, $php), [], $named($go, $php))],
        [$change(idsOf($rust), [], $named($rust))],
        [$change([], idsOf($rust, $go, $php), $named($rust, $go, $php))],
    ])->and(ActivityLogEntry::query()->where('resource', 'series')->pluck('event')->unique()->all())->toBe(['updated'])
        ->and(ActivityLogEntry::query()->where('resource', 'tags')->pluck('event')->countBy()->all())->toBe(['attach' => 3, 'detach' => 3]);
});

it('names a related record as far as the reader sees it', function () {
    [$series, [$rust, $go]] = seriesWithTags();
    tagged($series, 'actions/attach', ['source' => 'desk', 'records' => idsOf($rust, $go)]);
    DB::table('series_tag')->where('tag_id', $rust->id)->delete();
    $rust->delete();
    // Moved to a tenant whose tags this one doesn't list.
    $go->update(['publication_id' => publication('theirs')->id]);

    expect(linksOf($series)[0][0])->toMatchArray(['new' => idsOf($rust, $go), 'optionLabels' => ['relationManager:tags' => [['label' => 'Rust', 'value' => (string) $rust->id]]]]);

    app()->bind(SeriesTags::class, fn (): RelationManager => new /** @extends RelationManager<Series, Tag> */ class extends RelationManager
    {
        public function relationship(Columns $owner): Relation
        {
            return $owner->tags;
        }

        public function form(Columns $columns): Form
        {
            return Form::make([]);
        }

        public function table(Columns $columns): Table
        {
            return Table::make([]);
        }

        public function isVisible(Model $owner): bool
        {
            return $owner->title !== 'Alpha';
        }
    });
    expect(linksOf($series))->toBe([[]]);
});
