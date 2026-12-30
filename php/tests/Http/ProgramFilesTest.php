<?php

declare(strict_types=1);

use Halogen\Records\UserRecords;
use Halogen\Testing\Reply;
use Halogen\Tests\Fixtures\Festival\Festival;
use Halogen\Tests\Fixtures\Festival\Gig;
use Halogen\Tests\Fixtures\Festival\GigResource;
use Halogen\Tests\Fixtures\Festival\Hall;
use Halogen\Tests\RosterTestCase;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\getJson;

uses(RosterTestCase::class);

function keptPng(string $letter, string $directory = 'speakers', string $disk = 'local'): string
{
    $path = kept($directory, $letter, 'png');
    Storage::disk($disk)->put($path, png());

    return $path;
}

/** @return TestResponse<Response> */
function roster(string $token, Festival $festival): TestResponse
{
    return WireTestCase::wire($token, 'GET', "/roster/api/festivals/{$festival->id}")->assertOk();
}

/**
 * @param  array<string, mixed>  $values
 * @return TestResponse<Response>
 */
function sendRoster(string $token, Festival $festival, array $values): TestResponse
{
    return WireTestCase::wire($token, 'PATCH', "/roster/api/festivals/{$festival->id}", $values, ['If-Match' => (string) roster($token, $festival)->headers->get('ETag')]);
}

/** @return list<string> */
function filesAt(string $record, string ...$places): array
{
    return array_map(fn (string $place): string => "http://localhost/roster/api/{$record}/files/{$place}", array_values($places));
}

it('takes the address of each file of a list that comes back, wherever its item is', function () {
    /** @var RosterTestCase $this */
    [$ada, $grace] = [keptPng('a'), keptPng('b')];
    $portrait = keptPng('c', 'portraits', 'public');
    $festival = festival([
        'speakers' => [['name' => 'Ada', 'photo' => $ada, 'photo_name' => 'Ada.png'], ['name' => 'Grace', 'photo' => $grace, 'photo_name' => null]],
        'sections' => [['type' => 'portrait', 'data' => ['name' => 'Ada', 'photo' => $portrait]]],
    ]);

    /** @var array{speakers: list<array<string, mixed>>, sections: list<array{type: string, data: array<string, mixed>}>} $read */
    $read = roster($this->token, $festival)->assertJsonPath('speakers.*.photo', filesAt("festivals/{$festival->id}", 'speakers.0.photo', 'speakers.1.photo'))
        ->assertJsonPath('sections.0.data.photo', Storage::disk('public')->url($portrait))->json();
    /** @var string $address */
    $address = $read['speakers'][1]['photo'];
    expect(WireTestCase::wire($this->token, 'GET', $address)->assertOk()->streamedContent())->toBe(Storage::disk('local')->get($grace));
    getJson($address)->assertUnauthorized();

    sendRoster($this->token, $festival, ['speakers' => array_reverse($read['speakers']), 'sections' => $read['sections']])->assertOk();
    expect(array_column($festival->refresh()->speakers, 'photo', 'name'))->toBe(['Grace' => $grace, 'Ada' => $ada])
        ->and($festival->sections[0]['data']['photo'])->toBe($portrait);
    Storage::disk('local')->assertExists([$ada, $grace]);
});

it('refuses an address that the read of the record doesn\'t give for the field', function () {
    /** @var RosterTestCase $this */
    $speakers = [['name' => 'Ada', 'photo' => keptPng('a'), 'photo_name' => null]];
    [$festival, $other] = [festival(['speakers' => $speakers]), festival(['speakers' => $speakers])];
    $festival->slots()->create(['title' => 'Doors', 'poster' => keptPng('b', 'posters')]);

    foreach ([...filesAt("festivals/{$festival->id}", 'slots.0.poster', 'speakers.1.photo', 'speakers.0.photo?token=1'), ...filesAt("festivals/{$other->id}", 'speakers.0.photo'), 'speakers.0.photo'] as $address) {
        sendRoster($this->token, $festival, ['speakers' => [['name' => 'Ada', 'photo' => $address]]])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/speakers/0/photo']);
    }
    expect($festival->refresh()->speakers)->toBe($speakers);
});

it('refuses a list that comes back without saying which item keeps its private file', function () {
    /** @var RosterTestCase $this */
    $photo = keptPng('a');
    $speakers = [['name' => 'Ada', 'photo' => $photo, 'photo_name' => 'Ada.png'], ['name' => 'Grace', 'photo' => null, 'photo_name' => null]];
    $festival = festival(['speakers' => $speakers]);

    foreach ([[['name' => 'Ada', 'photo' => null], ['name' => 'Alan', 'photo' => null]], [['name' => 'Ada'], ['name' => 'Alan', 'photo' => null]]] as $sent) {
        sendRoster($this->token, $festival, ['speakers' => $sent])->assertUnprocessable()->assertJsonPath('errors.*.pointer', ['/speakers/0/photo', '/speakers/1/photo']);
    }

    expect($festival->refresh()->speakers)->toBe($speakers);
    Storage::disk('local')->assertExists($photo);
});

it('removes a private file of a list\'s item where the script says so', function () {
    /** @var RosterTestCase $this */
    [$ada, $grace] = [keptPng('a'), keptPng('b')];
    $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => $ada], ['name' => 'Grace', 'photo' => $grace]]]);

    sendRoster($this->token, $festival, ['speakers' => [['name' => 'Ada', 'photo' => []]]])->assertOk()->assertJsonPath('speakers', [['name' => 'Ada', 'photo' => null]]);
    expect($festival->refresh()->speakers)->toBe([['name' => 'Ada', 'photo' => null, 'photo_name' => null]])->and(Storage::disk('local')->allFiles())->toBe([]);

    $festival->update(['speakers' => [['name' => 'Ada', 'photo' => keptPng('c')]]]);
    sendRoster($this->token, $festival, ['speakers' => []])->assertOk();
    expect(Storage::disk('local')->allFiles())->toBe([]);
});

it('takes null for the files of a list that holds no private one', function () {
    /** @var RosterTestCase $this */
    $portrait = keptPng('a', 'portraits', 'public');
    $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => null]], 'sections' => [['type' => 'portrait', 'data' => ['name' => 'Ada', 'photo' => $portrait]]]]);

    /** @var array{speakers: list<array<string, mixed>>, sections: list<array{type: string, data: array<string, mixed>}>} $read */
    $read = roster($this->token, $festival)->json();
    $read['speakers'][0]['name'] = 'Grace';
    $read['sections'][0]['data']['name'] = 'Grace';
    sendRoster($this->token, $festival, ['speakers' => $read['speakers'], 'sections' => $read['sections']])->assertOk();
    expect($festival->refresh()->speakers[0]['name'])->toBe('Grace')->and($festival->sections[0]['data']['photo'])->toBe($portrait);

    sendRoster($this->token, $festival, ['sections' => [['type' => 'portrait', 'data' => ['name' => 'Grace', 'photo' => null]]]])->assertOk();
    Storage::disk('public')->assertMissing($portrait);
});

it('keeps the private file of each related record that comes back, wherever it is in the list', function () {
    /** @var RosterTestCase $this */
    [$doors, $talk] = [keptPng('a', 'posters'), keptPng('b', 'posters')];
    $festival = festival();
    $festival->slots()->create(['title' => 'Doors', 'poster' => $doors]);
    $festival->slots()->create(['title' => 'Talk', 'poster' => $talk]);

    /** @var list<array<string, mixed>> $read */
    $read = roster($this->token, $festival)->assertJsonPath('slots.*.poster', filesAt("festivals/{$festival->id}", 'slots.0.poster', 'slots.1.poster'))->json('slots');
    $slots = array_reverse($read);
    $slots[1]['title'] = 'Doors open';
    sendRoster($this->token, $festival, ['slots' => [['title' => 'Coffee', 'poster' => null], ...$slots]])->assertOk();
    expect($festival->slots()->orderBy('id')->pluck('poster', 'title')->all())->toBe(['Doors open' => $doors, 'Talk' => $talk, 'Coffee' => null]);

    /** @var array{array<string, mixed>, array<string, mixed>} $read */
    $read = roster($this->token, $festival)->json('slots');
    [$first, $second] = $read;
    sendRoster($this->token, $festival, ['slots' => [[...$first, 'poster' => []], $second]])->assertOk();
    expect($festival->slots()->orderBy('id')->pluck('poster', 'title')->all())->toBe(['Doors open' => null, 'Talk' => $talk]);
    Storage::disk('local')->assertMissing($doors)->assertExists($talk);
});

it('keeps the private file of the record that a layout writes', function () {
    /** @var RosterTestCase $this */
    $plan = keptPng('a', 'plans');
    $hall = Hall::query()->create(['name' => 'Town hall', 'email' => 'hall@example.com', 'plan' => $plan]);
    $gig = Gig::query()->create(['title' => 'Opening', 'hall_id' => $hall->id]);
    $gigs = UserRecords::of(GigResource::class, $this->editor, 'roster');

    /** @var array<string, mixed> $read */
    $read = $gigs->read($gig)->attributes['hall'];
    $gigs->update($gig, ['hall' => [...$read, 'name' => 'City hall']]);
    expect($read['plan'])->toBeNull()->and($hall->refresh()->only(['name', 'plan']))->toBe(['name' => 'City hall', 'plan' => $plan]);

    $gigs->update($gig, ['hall' => [...$read, 'plan' => []]]);
    expect($hall->refresh()->plan)->toBeNull();
    Storage::disk('local')->assertMissing($plan);
});

it('keeps the files where an MCP client or the assistant sends back what it read', function () {
    /** @var RosterTestCase $this */
    [$photo, $poster] = [keptPng('a'), keptPng('b', 'posters')];
    $festival = festival(['speakers' => [['name' => 'Ada', 'photo' => $photo]]]);
    $festival->slots()->create(['title' => 'Doors', 'poster' => $poster]);
    $at = ['resource' => 'festivals', 'key' => (string) $festival->id];

    /** @var array{version: string, attributes: array{speakers: list<array<string, mixed>>, slots: list<array<string, mixed>>}} $read */
    $read = tool($this->token, 'get-record', $at, path: '/roster/mcp')->json('result.structuredContent');
    $refused = tool($this->token, 'update-record', [...$at, 'version' => $read['version'], 'values' => ['speakers' => $read['attributes']['speakers']]], path: '/roster/mcp');
    expect($refused->json('result.isError'))->toBeTrue();
    $refused->assertSee('speakers.0.photo')->assertDontSee($photo);
    tool($this->token, 'update-record', [...$at, 'version' => $read['version'], 'values' => ['slots' => [[...$read['attributes']['slots'][0], 'title' => 'Doors open']]]], path: '/roster/mcp');
    expect($festival->slots()->sole()->only(['title', 'poster']))->toBe(['title' => 'Doors open', 'poster' => $poster]);

    actingAs($this->editor);
    $fake = $this->fakeAssistant(
        Reply::call('get-record', $at),
        Reply::call('update-record', fn (array $read): array => [...$at, 'version' => $read['version'], 'values' => ['speakers' => data_get($read, 'attributes.speakers')]]),
        Reply::call('get-record', $at),
        Reply::call('update-record', fn (array $read): array => [...$at, 'version' => $read['version'], 'values' => ['slots' => [['id' => data_get($read, 'attributes.slots.0.id'), 'title' => 'Curtain', 'poster' => data_get($read, 'attributes.slots.0.poster')]]]]),
    );
    $chat = $this->panel('roster')->assistant();
    $asked = $chat->send('Change it')->assertProposed('update-record');
    expect($asked->called('tool-output-error', 'update-record'))->toHaveCount(1)->and(json_encode($asked->chunks))->not->toContain($poster);
    $fake->script(Reply::text('Done'));
    $chat->approve($asked);
    expect($festival->slots()->sole()->only(['title', 'poster']))->toBe(['title' => 'Curtain', 'poster' => $poster]);
    Storage::disk('local')->assertExists([$photo, $poster]);
});
