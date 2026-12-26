<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Events\RecordUpdated;
use Halogen\Tests\FestivalTestCase;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\Hall;
use Halogen\Tests\Fixtures\Festival\Slot;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;

uses(FestivalTestCase::class);

beforeEach(fn () => switchTo(user('admin')));

/** @param array<string, mixed> $values */
function saveFestival(Festival $festival, array $values): void
{
    patchJson("/festival/festivals/{$festival->id}", ['title' => $festival->title, ...$values])->assertRedirect()->assertSessionHasNoErrors();
}

/** @return list<array<string, mixed>> The changes of the newest entry of a record. */
function newest(string $path): array
{
    /** @var list<array<string, mixed>> */
    return get("/festival/{$path}", [
        'X-Inertia' => 'true', 'X-Inertia-Version' => version('festival'), 'X-Inertia-Partial-Component' => 'Halogen/Resources/View', 'X-Inertia-Partial-Data' => 'activity',
    ])->assertOk()->json('props.activity.data.0.changes');
}

/** @return list<Slot> */
function programmeOf(Festival $festival): array
{
    return array_map(fn (int $at): Slot => Slot::query()->create(['festival_id' => $festival->id, 'title' => "Set {$at}", 'minutes' => 30, 'position' => $at])->refresh(), [1, 2, 3]);
}

function entries(): int
{
    return ActivityLogEntry::query()->count();
}

it('says which items a save changed, added, removed and moved', function () {
    $festival = festival();
    [$one, $two, $three] = programmeOf($festival);
    $item = fn (Slot $slot, array $values = []): array => ['id' => (string) $slot->id, 'title' => $slot->title, 'minutes' => 30, ...$values];
    $sent = [];
    Event::listen(function (RecordUpdated $event) use (&$sent): void {
        $sent = $event->changes;
    });

    saveFestival($festival, ['slots' => [$item($one), $item($two), $item($three)]]);
    expect(entries())->toBe(0);

    saveFestival($festival, ['slots' => [$item($one), $item($two, ['minutes' => 45]), $item($three)]]);
    [$change] = newest("festivals/{$festival->id}");
    expect(entries())->toBe(1)
        ->and($change)->toMatchArray(['field' => 'slots', 'label' => 'Slots', 'itemKeys' => ['slots' => 'id', 'slots.cues' => 'id']])
        ->and($change)->not->toHaveKeys(['restorable', 'optionLabels', 'masked'])
        // An item that stayed as it was is its key alone.
        ->and($change['old'])->toBe([['id' => $one->id], ['id' => $two->id, 'title' => 'Set 2', 'minutes' => 30, 'room' => null], ['id' => $three->id]])
        ->and(data_get($change, 'new.1.minutes'))->toBe(45)
        ->and(data_get($change, 'new.0'))->toBe(['id' => $one->id])
        // The host's listeners take the list as the form sent it.
        ->and(data_get($sent, 'slots.0.title'))->toBe('Set 1');

    saveFestival($festival, ['slots' => [$item($three), $item($one)]]);
    [$change] = newest("festivals/{$festival->id}");
    expect(data_get($change, 'old.*.id'))->toBe([$one->id, $two->id, $three->id])
        // Nobody can tell whether the resource's query held the slot that is gone, so its key shows alone.
        ->and(data_get($change, 'old.1'))->toBe(['id' => $two->id])
        ->and($change['new'])->toBe([['id' => $three->id], ['id' => $one->id]]);

    saveFestival($festival, ['slots' => [$item($three), $item($one), ['title' => 'Encore', 'minutes' => 10, 'cues' => [['name' => 'Lights']]]]]);
    [$change] = newest("festivals/{$festival->id}");
    expect($change['old'])->toBe([['id' => $three->id], ['id' => $one->id]])
        ->and(data_get($change, 'new.2.title'))->toBe('Encore')
        ->and(data_get($change, 'new.2.cues.0.name'))->toBe('Lights')
        ->and(entries())->toBe(3);
});

it('says what a save changed of the items inside an item', function () {
    $festival = festival();
    $slot = Slot::query()->create(['festival_id' => $festival->id, 'title' => 'Doors', 'minutes' => 30, 'position' => 1])->refresh();
    [$one, $two] = [$slot->cues()->create(['name' => 'Lights']), $slot->cues()->create(['name' => 'Smoke'])];
    saveFestival($festival, ['slots' => [['id' => (string) $slot->id, 'title' => 'Doors', 'minutes' => 30, 'cues' => [['id' => $one->id, 'name' => 'House lights'], ['id' => $two->id, 'name' => 'Smoke']]]]]);

    [$change] = newest("festivals/{$festival->id}");
    expect(data_get($change, 'old.0.cues'))->toBe([['id' => $one->id, 'name' => 'Lights'], ['id' => $two->id]])
        ->and(data_get($change, 'new.0.cues.0.name'))->toBe('House lights');
});

it('shows an item with its key and the fields of the reader\'s form', function () {
    $festival = festival();
    [$one, $two, $three] = programmeOf($festival);
    $item = fn (Slot $slot, array $values = []): array => ['id' => (string) $slot->id, 'title' => $slot->title, 'minutes' => 30, ...$values];
    saveFestival($festival, ['slots' => [$item($one, ['minutes' => 35]), $item($two, ['title' => 'Headliner']), $item($three)]]);
    $entry = ActivityLogEntry::query()->sole();
    // The items of an earlier form, whose field is gone.
    $entry->forceFill(['changes' => array_map(fn (array $change): array => [
        ...$change, 'old' => array_map(fn (mixed $item): array => [...(array) $item, 'fee' => 90], (array) $change['old']), 'new' => array_map(fn (mixed $item): array => [...(array) $item, 'fee' => 95], (array) $change['new']),
    ], $entry->changes)])->save();
    expect(data_get(newest("festivals/{$festival->id}"), '0.new.0'))->toBe(['id' => $one->id, 'title' => 'Set 1', 'minutes' => 35, 'room' => null]);

    // The resource of the slots keeps it from the reader.
    $two->forceFill(['secret' => true])->save();
    $seen = newest("festivals/{$festival->id}");
    expect(data_get($seen, '0.old.*.id'))->toBe([$one->id, $three->id])
        ->and((string) json_encode($seen))->not->toContain('Headliner');

    $one->delete();
    expect(newest("festivals/{$festival->id}"))->toBe([]);
});

it('says which rows of a join table a save changed', function () {
    $festival = festival();
    [$one, $two, $three] = array_map(fn (string $name): Band => Band::query()->create(['name' => $name])->refresh(), ['The Cures', 'Portisfoot', 'Massive Attic']);
    $festival->bands()->attach([$one->id => ['fee' => 100], $two->id => ['fee' => 200]]);

    saveFestival($festival, ['bands' => [['id' => $two->id, 'fee' => 200], ['id' => $one->id, 'fee' => 100]]]);
    expect(entries())->toBe(0);

    saveFestival($festival, ['bands' => [['id' => $one->id, 'fee' => 150], ['id' => $three->id, 'fee' => 50]]]);
    [$change] = newest("festivals/{$festival->id}");
    expect($change['itemKeys'])->toBe(['bands' => 'id'])
        ->and($change['old'])->toEqual([['id' => $one->id, 'fee' => 100], ['id' => $two->id, 'fee' => 200]])
        ->and($change['new'])->toEqual([['id' => $one->id, 'fee' => 150], ['id' => $three->id, 'fee' => 50]])
        ->and(collect((array) data_get($change, 'optionLabels'))->flatten(1)->pluck('label')->sort()->values()->all())->toBe(['Massive Attic', 'Portisfoot', 'The Cures']);

    // The resource of the bands narrows its query, so a deleted one is a key, as is one that the reader may not list.
    $two->delete();
    $three->forceFill(['secret' => true])->save();
    expect(collect((array) data_get(newest("festivals/{$festival->id}"), '0.optionLabels'))->flatten(1)->pluck('label')->all())->toBe(['The Cures']);
});

it('says what a save changed of the record that a layout edits, by its fields', function () {
    $hall = Hall::query()->create(['name' => 'Roundhouse', 'email' => 'desk@roundhouse.test'])->refresh();
    $gig = Gig::query()->create(['title' => 'Opening night', 'hall_id' => $hall->id])->refresh();
    patchJson("/festival/gigs/{$gig->id}", ['title' => $gig->title, 'hall' => ['id' => (string) $hall->id, 'name' => 'Round House', 'email' => 'desk@roundhouse.test', 'door_code' => '4711']])->assertRedirect()->assertSessionHasNoErrors();

    $changes = newest("gigs/{$gig->id}");
    expect($changes)->toHaveCount(2)
        ->and($changes[0])->toMatchArray(['field' => 'hall.name', 'label' => 'Hall: Name', 'old' => 'Roundhouse', 'new' => 'Round House'])
        ->and($changes[1])->toBe(['field' => 'hall.door_code', 'label' => 'Hall: Door code', 'new' => null, 'old' => null, 'masked' => true])
        ->and((string) json_encode(ActivityLogEntry::query()->sole()->changes))->not->toContain('4711');

    switchTo(user('editor', 'grace@example.com'));
    expect(array_column(newest("gigs/{$gig->id}"), 'field'))->toBe(['hall.name']);
});

it('names the records that the items choose', function () {
    $festival = festival();
    [$one, $two] = array_map(fn (string $name): Band => Band::query()->create(['name' => $name])->refresh(), ['The Cures', 'Portisfoot']);
    $story = fn (Band $band): array => ['sections' => [['type' => 'story', 'data' => ['title' => 'On tour', 'band_id' => (string) $band->id]]]];
    saveFestival($festival, $story($one));
    saveFestival($festival, $story($two));

    expect(collect((array) data_get(newest("festivals/{$festival->id}"), '0.optionLabels'))->get('sections.story.band_id'))->toBe([['label' => 'The Cures', 'value' => (string) $one->id], ['label' => 'Portisfoot', 'value' => (string) $two->id]]);
});
