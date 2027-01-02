<?php

declare(strict_types=1);

use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Fixtures\Enums\MeetupLevel;
use Halogen\Tests\Fixtures\Models\Meetup;
use Illuminate\Support\Facades\DB;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(CommunityTestCase::class);

beforeEach(fn () => actingAs(user('admin')));

/**
 * @param  array<string, mixed>  $values
 * @return array<string, mixed>
 */
function meetup(array $values = []): array
{
    return [
        'format' => 'online', 'seats' => '50', 'is_free' => false, 'time_zone' => 'Asia/Ho_Chi_Minh', 'noise' => 3, 'markup' => '{"@type": "Event", "offers": {}}',
        ...$values,
    ];
}

/** @param array<string, mixed> $values */
function stored(array $values = []): Meetup
{
    postJson('/community/meetups', meetup($values))->assertSessionHasNoErrors()->assertRedirect();

    return Meetup::query()->latest('id')->firstOrFail();
}

function editing(Meetup $meetup): object
{
    $record = data_get(propsOf(get("/community/meetups/{$meetup->id}/edit"), 'ResourcesEditProps'), 'record');
    assert(is_object($record));

    return $record;
}

/** @return array<mixed> */
function row(): array
{
    // MySQL writes a JSON column's text with spaces of its own.
    return array_map(
        fn (mixed $value): mixed => is_string($value) && preg_match('/^[\[{]/', $value) === 1 ? json_encode(json_decode($value, flags: JSON_THROW_ON_ERROR), JSON_THROW_ON_ERROR) : $value,
        (array) DB::table('meetups')->latest('id')->first(),
    );
}

it('writes each field as its column holds it, and shows it to the browser again', function () {
    $meetup = stored([
        'levels' => ['2', '1'], 'rooms' => ['2'], 'topics' => ['rust', 'php'], 'country' => 'VN', 'languages' => ['pt-BR', 'en'],
        'tags' => [' rust ', '', 'ops'], 'keywords' => ['async', 'traits'], 'links' => ['0' => 'https://a.example', '1' => ''],
        'sponsors' => [['Zed', 'gold'], ['Ada', null]], 'color' => '#F97316', 'tint' => 'oklch(0.7 0.15 200 / 50%)', 'icon' => 'coffee',
        'ages' => [18, 65.5], 'door_code' => '0420', 'phone' => '024 3826 0199', 'opens_at' => '08:30', 'party_at' => '2026-03-08T02:30',
        'starts_at' => '2026-03-01T02:30:00Z', 'ends_at' => '2026-03-01T04:00:00Z', 'serial' => '42-xY',
    ]);

    expect(row())->toMatchArray([
        'format' => 'online', 'levels' => '[2,1]', 'seats' => 50, 'rooms' => '[2]', 'is_free' => 0, 'topics' => '["rust","php"]', 'country' => 'VN',
        'languages' => '["pt-BR","en"]', 'tags' => '["rust","ops"]', 'keywords' => 'async,traits', 'links' => '{"0":"https:\/\/a.example","1":""}',
        'sponsors' => '[["Zed","gold"],["Ada",""]]', 'color' => '#F97316', 'tint' => 'oklch(0.7 0.15 200 / 50%)', 'icon' => 'coffee', 'noise' => 3,
        'ages' => '[18,65.5]', 'markup' => '{"@type":"Event","offers":{}}', 'door_code' => '0420', 'phone' => '+842438260199', 'opens_at' => '08:30:00',
        'starts_at' => '2026-02-28 21:30:00', 'ends_at' => '2026-02-28 23:00:00', 'serial' => '42-xY',
    ])->and($meetup->levels->all())->toBe([MeetupLevel::Regular, MeetupLevel::FirstTimer]);

    expect(editing($meetup))->toHaveProperties([
        'format' => 'online', 'levels' => ['2', '1'], 'seats' => 50, 'rooms' => ['2'], 'is_free' => false, 'tags' => ['rust', 'ops'],
        'keywords' => ['async', 'traits'], 'sponsors' => [['Zed', 'gold'], ['Ada', '']], 'ages' => [18, 65.5], 'opens_at' => '08:30:00',
        'markup' => "{\n    \"@type\": \"Event\",\n    \"offers\": {}\n}", 'starts_at' => '2026-03-01T02:30:00Z',
    ])->and(json_encode(data_get(editing($meetup), 'links'), JSON_UNESCAPED_SLASHES))->toBe('{"0":"https://a.example","1":""}');
});

it('keeps what is no text in the pairs that the record holds', function () {
    $meetup = stored();
    // In the order in which MySQL keeps the keys of an object.
    $links = ['note' => 'a', 'open' => true, 'size' => ['w' => ' 1 ', 'unit' => ''], 'ratio' => 0.5, 'weight' => 250];
    $sponsors = [['Zed', 3], ['Ada', 'gold']];
    DB::table('meetups')->update(['links' => json_encode($links), 'sponsors' => json_encode($sponsors)]);
    $held = fn (string $column) => expect(DB::table('meetups')->value($column))->json();

    patchJson("/community/meetups/{$meetup->id}", ['noise' => 4, 'links' => $links, 'sponsors' => $sponsors])->assertRedirect();
    $held('links')->toBe($links);
    $held('sponsors')->toBe($sponsors);

    // The browser writes every row as text once one changes.
    $texts = ['note' => 'b', 'open' => 'false', 'ratio' => '0.5', 'weight' => '250'];
    patchJson("/community/meetups/{$meetup->id}", ['links' => $texts, 'sponsors' => [['Ada', 'gold'], ['Zed', '3']]])->assertRedirect();
    $held('links')->toBe(['note' => 'b', 'open' => 'false', 'ratio' => 0.5, 'weight' => 250]);
    $held('sponsors')->toBe([['Ada', 'gold'], ['Zed', 3]]);

    patchJson("/community/meetups/{$meetup->id}", ['links' => ['weight' => 260]])->assertOnlyJsonValidationErrors('links');
    patchJson("/community/meetups/{$meetup->id}", ['links' => ['weight' => '0250']])->assertRedirect();
    $held('links')->toBe(['weight' => '0250']);
    DB::table('meetups')->update(['links' => json_encode($links)]);
    patchJson("/community/meetups/{$meetup->id}", ['links' => ['floor' => 250]])->assertOnlyJsonValidationErrors('links');
    patchJson("/community/meetups/{$meetup->id}", ['sponsors' => [['Zed', 4]]])->assertOnlyJsonValidationErrors('sponsors');
});

it('keeps what an object holds once its field keeps an order', function () {
    $meetup = stored();
    DB::table('meetups')->update(['sponsors' => '{"Zed": 3, "Ada": {"tier": 1}}']);

    patchJson("/community/meetups/{$meetup->id}", ['sponsors' => [['Zed', 3], ['Ada', ['tier' => 1]]]])->assertValid()->assertRedirect();
    expect(DB::table('meetups')->value('sponsors'))->json()->toBe([['Zed', 3], ['Ada', ['tier' => 1]]]);
});

it('writes an empty list, an empty object, null or the default for what a create leaves out', function () {
    config(['meetups.time_zone' => 'UTC']);
    $values = meetup();
    unset($values['time_zone']);
    postJson('/community/meetups', $values)->assertRedirect();
    $meetup = Meetup::query()->sole();

    expect(row())->toMatchArray([
        'levels' => '[]', 'rooms' => '[]', 'topics' => '[]', 'country' => null, 'time_zone' => 'UTC', 'languages' => '[]', 'tags' => '[]', 'keywords' => null,
        'links' => '{}', 'sponsors' => '[]', 'color' => null, 'tint' => '', 'icon' => 'mic', 'ages' => null, 'door_code' => null, 'phone' => null,
        'opens_at' => null, 'party_at' => null, 'starts_at' => null, 'ends_at' => null, 'serial' => null,
    ])->and(json_encode(data_get(editing($meetup), 'links')))->toBe('{}');
});

it('starts the create page with the default that a closure gives the request', function () {
    config(['meetups.time_zone' => 'Asia/Tokyo']);
    $props = propsOf(get('/community/meetups/create'), 'ResourcesCreateProps');
    $fields = collect((array) data_get($props, 'resource.form.components'))->keyBy('name');

    expect(data_get($fields['time_zone'], 'default'))->toBe('Asia/Tokyo')
        ->and(json_encode(data_get($fields['links'], 'default')))->toBe('{}')
        ->and(data_get($fields['format'], 'options.0'))->toHaveProperties(['value' => 'in-person', 'label' => 'At a venue'])
        ->and(data_get($fields['format'], 'icons.online'))->toBe('video')
        ->and(data_get($fields['format'], 'colors.online'))->toBe('info')
        ->and(data_get($fields['levels'], 'options.0'))->toHaveProperties(['value' => '1', 'label' => 'First timer']);
});

it('refuses what the user could not choose', function (string $field, mixed $value) {
    postJson('/community/meetups', meetup([$field => $value]))->assertUnprocessable()->assertOnlyJsonValidationErrors($field);
    expect(Meetup::query()->count())->toBe(0);

    $meetup = stored();
    patchJson("/community/meetups/{$meetup->id}", [$field => $value])->assertUnprocessable()->assertOnlyJsonValidationErrors($field);
})->with([
    'an unknown case' => ['format', 'hybrid'],
    'no case' => ['format', null],
    'a case of spaces' => ['format', '  '],
    'a list for one' => ['format', ['online']],
    'a boolean for a text' => ['format', true],
    'an unknown case in a list' => ['levels', ['1', '3']],
    'one for a list' => ['levels', '1'],
    'a map for a list' => ['levels', ['a' => '1']],
    'a list in a list' => ['levels', [['1']]],
    'an unknown number' => ['seats', 30],
    'a number written another way' => ['seats', '050'],
    'a number with a fraction' => ['seats', 50.5],
    'too many' => ['rooms', ['1', '2']],
    'a text for yes' => ['is_free', 'true'],
    'no answer' => ['is_free', null],
    'a disabled option' => ['topics', ['rust', 'go']],
    'an unknown country' => ['country', 'vn'],
    'a time zone that no select offers' => ['time_zone', 'Etc/GMT+5'],
    'a language left out' => ['languages', ['vi']],
    'too many tags' => ['tags', ['a', 'b', 'c', 'd']],
    'far too many tags' => ['tags', ['a', 'b', 'c', 'd', 'e', 'f']],
    'a number for a tag' => ['tags', [1]],
    'a list for a tag' => ['keywords', [['a']]],
    'a list for pairs' => ['links', ['a' => ['b']]],
    'a map for ordered pairs' => ['sponsors', ['Zed' => 'gold']],
    'three for a pair' => ['sponsors', [['a', 'b', 'c']]],
    'a style for a color' => ['color', '#fff;background:url(https://evil.example)'],
    'another notation' => ['color', 'rgb(1, 2, 3)'],
    'a function for a color' => ['tint', 'oklch(var(--x) 0 0)'],
    'two colors' => ['tint', 'oklch(0.7 0.15 200), red'],
    'an icon left out' => ['icon', 'bell'],
    'an unknown icon' => ['icon', '<svg onload=alert(1)>'],
    'a number out of bounds' => ['noise', 11],
    'half a number' => ['noise', 2.5],
    'an end out of bounds' => ['ages', [10, 20]],
    'ends that cross' => ['ages', [40, 20]],
    'one end' => ['ages', [40]],
    'an end that is no number' => ['ages', [20, 'x']],
    'broken JSON' => ['markup', '{'],
    'no JSON' => ['markup', ''],
    'null as JSON' => ['markup', ' null '],
    'a short code' => ['door_code', '042'],
    'letters for a code' => ['door_code', 'abcd'],
    'no phone number' => ['phone', 'javascript:alert(1)'],
    'a phone number of another country' => ['phone', '+1 415 555 2671'],
    'a time too early' => ['opens_at', '06:45'],
    'a time too late' => ['opens_at', '22:15:00'],
    'a time off the step' => ['opens_at', '08:20'],
    'no time' => ['opens_at', '25:00'],
    'a wall time in a time zone' => ['party_at', '2026-03-01T10:00:00Z'],
    'a wall time too early' => ['party_at', '2025-12-31T23:59:59'],
    'another shape' => ['serial', "42-xY\n1"],
]);

it('words the refusals that Laravel has no message for', function () {
    postJson('/community/meetups', meetup([
        'ages' => [40, 20], 'opens_at' => '06:00', 'tags' => range('a', 'f'), 'starts_at' => '2026-12-24T15:00:00Z', 'ends_at' => '2026-12-24T14:15:00Z',
    ]))->assertJsonValidationErrors([
        'ages' => "The ages field's low end must not be above its high end.",
        'opens_at' => 'The opens at field must be a time after or equal to 07:00:00.',
        'tags' => 'The tags field has more than 5 items.',
        'starts_at' => "The starts at field must be a date that can be picked, which 2026-12-25 isn't.",
        'ends_at' => "The ends at field's minutes must be a multiple of 30.",
    ]);
    postJson('/community/meetups', meetup(['starts_at' => '2026-03-01T02:30:00Z']))
        ->assertJsonValidationErrors(['ends_at' => 'The ends at field is required when starts at is present.']);
    postJson('/community/meetups', meetup(['ends_at' => '2026-03-01T02:30:00Z']))
        ->assertJsonValidationErrors(['starts_at' => 'The starts at field is required when ends at is present.']);
});

it('compares the end of a range that the record keeps', function () {
    $meetup = stored(['starts_at' => '2026-03-01T02:30:00Z', 'ends_at' => '2026-03-01T04:00:00Z']);
    $write = fn (array $values) => patchJson("/community/meetups/{$meetup->id}", $values);

    $write(['starts_at' => '2026-03-01T05:00:00Z'])->assertOnlyJsonValidationErrors('starts_at');
    $write(['ends_at' => '2026-03-01T02:00:00Z'])->assertOnlyJsonValidationErrors('ends_at');
    $write(['ends_at' => null])->assertOnlyJsonValidationErrors('ends_at');
    $write(['starts_at' => '2026-03-01T04:00:00Z'])->assertRedirect();
    $write(['starts_at' => null, 'ends_at' => null])->assertRedirect();
    expect(row())->toMatchArray(['starts_at' => null, 'ends_at' => null]);
});

it('keeps the choice that the record holds though its option is disabled or gone, and no other', function (string $field, mixed $held, mixed $kept, mixed $other) {
    $meetup = stored();
    DB::table('meetups')->update([$field => is_array($held) ? json_encode($held) : $held]);

    patchJson("/community/meetups/{$meetup->id}", ['noise' => 4, $field => $kept])->assertValid()->assertRedirect();
    patchJson("/community/meetups/{$meetup->id}", [$field => $other])->assertOnlyJsonValidationErrors($field);
    postJson('/community/meetups', meetup([$field => $kept]))->assertOnlyJsonValidationErrors($field);
})->with([
    'a disabled option of a list' => ['topics', ['go'], ['rust', 'go'], ['go', 'cobol']],
    'an option of a list that is gone' => ['topics', ['cobol'], ['rust', 'cobol'], ['cobol', 'go']],
    'an option that is gone' => ['seats', 30, '30', '31'],
    'an icon that is gone' => ['icon', 'newspaper', 'newspaper', 'bell'],
    'a number of a list that is gone' => ['rooms', [3], ['3'], ['4']],
    'a code that the field offers no more' => ['languages', ['vi'], ['en', 'vi'], ['vi', 'fr']],
]);

it('keeps the type of a number whose option is gone from a list', function () {
    $meetup = stored();
    DB::table('meetups')->update(['rooms' => '[3]']);

    patchJson("/community/meetups/{$meetup->id}", ['rooms' => ['3']])->assertValid()->assertRedirect();
    expect(row()['rooms'])->toBe('[3]');
});

it('decides on each request which options are disabled', function () {
    config(['meetups.without_php' => true]);
    postJson('/community/meetups', meetup(['topics' => ['php']]))->assertOnlyJsonValidationErrors('topics');
    config(['meetups.without_php' => false]);
    postJson('/community/meetups', meetup(['topics' => ['php']]))->assertRedirect();
});

it('keeps the digits of a wall time whatever the application\'s time zone', function () {
    $meetup = stored(['party_at' => '2026-07-01T20:15:00']);

    expect(row()['party_at'])->toBe('2026-07-01 20:15:00')
        ->and(data_get(editing($meetup), 'party_at'))->toBe('2026-07-01T20:15:00');
});

it('compares a phone number in E.164 with the others', function () {
    stored(['phone' => '+842438260199']);

    postJson('/community/meetups', meetup(['phone' => '024 3826 0199']))->assertOnlyJsonValidationErrors('phone');
});
