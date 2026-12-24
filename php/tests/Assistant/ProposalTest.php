<?php

declare(strict_types=1);

use Halogen\Testing\AssistantAnswer;
use Halogen\Testing\AssistantTester;
use Halogen\Testing\FakeAssistant;
use Halogen\Testing\Reply;
use Halogen\Tests\BookingTestCase;
use Halogen\Tests\Fixtures\Festival\Allowance;
use Halogen\Tests\Fixtures\Festival\Band;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;

uses(BookingTestCase::class);

/**
 * @param  array<string, mixed>  $values
 * @return array{AssistantTester, AssistantAnswer, FakeAssistant}
 */
function proposedSave(BookingTestCase $test, Festival $festival, array $values): array
{
    actingAs(User::query()->forceCreate(['name' => 'Ada', 'email' => uniqid().'@example.com', 'password' => 'x', 'role' => 'admin']));
    $at = ['resource' => 'festivals', 'key' => (string) $festival->id];
    $fake = $test->fakeAssistant(Reply::call('get-record', $at), Reply::call('update-record', fn (array $read): array => [...$at, 'version' => $read['version'], 'values' => $values]));
    $chat = $test->panel('booking')->assistant();

    return [$chat, $chat->send('Change it')->assertProposed('update-record'), $fake];
}

/** @return list<string> Those of the texts that the value holds. */
function heldIn(mixed $value, string ...$texts): array
{
    return array_values(array_filter($texts, fn (string $text): bool => str_contains((string) json_encode($value), $text)));
}

it('names each secret of a list\'s items that a save sets, over a value that stays hidden', function () {
    /** @var BookingTestCase $this */
    $festival = Festival::query()->create(['title' => 'June', 'contracts' => [
        ['party' => 'Acme', 'pin' => 'old-pin', 'guests' => [['name' => 'Bo', 'code' => 'old-code']]],
        ['party' => 'Bolt', 'pin' => 'kept-pin', 'guests' => []],
    ]]);
    [$chat, $asked, $fake] = proposedSave($this, $festival, ['contracts' => [
        ['party' => 'Acme', 'pin' => 'new-pin', 'guests' => [['name' => 'Bo', 'code' => 'new-code']]],
        ['party' => 'Bolt', 'pin' => 'kept-pin', 'guests' => []],
    ]]);

    $changes = data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor.changes');
    expect($changes)->toEqual([
        ['field' => 'contracts.0.pin', 'label' => 'Contracts 1 · PIN', 'masked' => true, 'new' => 'new-pin', 'old' => null],
        ['field' => 'contracts.0.guests.0.code', 'label' => 'Contracts 1 · Guests 1 · Code', 'masked' => true, 'new' => 'new-code', 'old' => null],
    ])->and(heldIn($asked->chunks, 'old-pin', 'old-code'))->toBe([])->and(heldIn($changes, 'kept-pin'))->toBe([]);

    $fake->script(Reply::text('Done.'));
    $chat->approve($asked);
    expect(heldIn(DB::table('halogen_activity_log')->get(), 'new-pin', 'new-code'))->toBe([]);
});

it('shows what changes of a list beside its secrets', function () {
    /** @var BookingTestCase $this */
    $festival = Festival::query()->create(['title' => 'June', 'contracts' => [['party' => 'Acme', 'pin' => 'old-pin', 'guests' => []]]]);
    [, $asked] = proposedSave($this, $festival, ['contracts' => [['party' => 'Acme', 'pin' => 'old-pin', 'guests' => []], ['party' => 'Bolt', 'pin' => 'first-pin', 'guests' => []]]]);

    $changes = data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor.changes');
    expect(data_get($changes, '*.field'))->toBe(['contracts', 'contracts.1.pin'])
        ->and(data_get($changes, '0.new.1.party'))->toBe('Bolt')
        ->and(heldIn($changes, 'old-pin'))->toBe([]);
});

it('counts the related records that a save deletes and unlinks', function (array $keeps, array $told) {
    /** @var BookingTestCase $this */
    $festival = Festival::query()->create(['title' => 'June']);
    $kept = [];
    foreach (['Opening', 'Main', 'Late'] as $title) {
        $slot = $festival->slots()->create(['title' => $title]);
        $cue = $slot->cues()->create(['name' => 'Lights']);
        if (isset($keeps[$title])) {
            $kept[] = ['id' => $slot->id, 'title' => $title, 'cues' => $keeps[$title] ? [['id' => $cue->id, 'name' => 'Lights']] : []];
        }
    }
    $festival->bands()->attach([Band::query()->create(['name' => 'One'])->id, Band::query()->create(['name' => 'Two'])->id]);
    [$chat, $asked, $fake] = proposedSave($this, $festival, ['slots' => $kept, 'bands' => []]);

    $card = data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor');
    $lines = array_filter((array) data_get($card, 'input'), fn (mixed $input): bool => is_string(data_get($input, 'value')));
    expect(array_values(array_map(fn (mixed $input): array => [data_get($input, 'label'), data_get($input, 'value')], $lines)))->toBe($told)
        ->and(data_get($card, 'destructive'))->toBeTrue()
        ->and(heldIn($card, '"value":[]'))->toBe([]);

    $fake->script(Reply::text('Done.'));
    $chat->approve($asked);
    expect($festival->slots()->count())->toBe(count($kept))->and($festival->bands()->count())->toBe(0);
})->with([
    'all of them' => [[], [['Bands', 'Detach 2 bands'], ['Slots', 'Delete 3 slots'], ['Slots', 'Delete 3 cues']]],
    'all but one' => [['Opening' => true], [['Bands', 'Detach 2 bands'], ['Slots', 'Delete 2 slots'], ['Slots', 'Delete 2 cues']]],
    'one cue' => [['Opening' => false, 'Main' => true, 'Late' => true], [['Bands', 'Detach 2 bands'], ['Slots', 'Delete 1 cue']]],
]);

it('says nothing of a deletion where a save keeps each related record', function () {
    /** @var BookingTestCase $this */
    $festival = Festival::query()->create(['title' => 'June']);
    $slot = $festival->slots()->create(['title' => 'Opening']);
    [, $asked] = proposedSave($this, $festival, ['slots' => [['id' => $slot->id, 'title' => 'Doors', 'cues' => []]]]);

    $card = data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor');
    expect(data_get($card, 'input.*.field'))->toBe(['slots'])->and(data_get($card, 'destructive'))->toBeNull();
});

it('shows what a save changes of a value that no column holds', function (?int $new) {
    /** @var BookingTestCase $this */
    $festival = Festival::query()->create(['title' => 'June']);
    Allowance::$kept = [$festival->id => 40];
    [$chat, $asked, $fake] = proposedSave($this, $festival, ['allowance' => $new]);

    $changes = data_get($asked->called('tool-approval-request', 'update-record'), '0.approvalDescriptor.changes');
    expect(data_get($changes, '*.field'))->toBe(['allowance'])
        ->and(data_get($changes, '0'))->toMatchArray(['label' => 'Allowance', 'old' => 40, 'new' => $new])
        ->and(Allowance::$kept[$festival->id])->toBe(40);

    $fake->script(Reply::text('Done.'));
    $chat->approve($asked);
    expect(Allowance::$kept[$festival->id])->toBe($new);
})->with([60, null]);
