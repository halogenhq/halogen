<?php

declare(strict_types=1);

use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Events\Origin;
use Halogen\Events\RecordUpdated;
use Halogen\Schema\ActivityOriginKind;
use Halogen\Tests\Fixtures\Wire\Desk;
use Halogen\Tests\WireTestCase;
use Illuminate\Support\Facades\Context;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\postJson;

uses(WireTestCase::class);

it('keeps which program made a change, and tells the readers its name alone', function () {
    $desk = new Desk;
    $token = WireTestCase::token($desk->ada);
    $during = null;
    Event::listen(function (RecordUpdated $event) use (&$during): void {
        $during = Origin::current();
    });
    WireTestCase::wire($token, 'PATCH', "/wire/forge/api/articles/{$desk->article->id}", ['title' => 'Owning'], ['If-Match' => '*'])->assertOk();
    $entry = ActivityLogEntry::query()->whereNot('event', 'access_token_created')->sole();

    expect($entry->origin)->toMatchArray(['kind' => 'api', 'client' => 'A script'])->toHaveKey('token')
        ->and($during)->toEqual(new Origin(ActivityOriginKind::Api, 'A script', $entry->origin['token'] ?? ''))
        ->and(Origin::current())->toBeNull()
        ->and(Context::allHidden())->not->toHaveKey('halogen.origin');
    $row = actingAs($desk->ada)->get('/wire/forge/activity')->assertOk()->inertiaProps('records.data.0');
    expect(json_encode($row))->toContain('Ada Lovelace via the API')
        ->and(str_contains((string) json_encode($row), $entry->origin['token'] ?? ''))->toBeFalse();
});

it('keeps the program of a run on the queue', function () {
    config(['queue.default' => 'database']);
    $desk = new Desk;
    $call = ['jsonrpc' => '2.0', 'id' => 1, 'method' => 'tools/call', 'params' => [
        'name' => 'run-action',
        'arguments' => ['resource' => 'articles', 'action' => 'feature-selected', 'keys' => [$desk->article->id]],
        '_meta' => ['io.modelcontextprotocol/protocolVersion' => '2026-07-28', 'io.modelcontextprotocol/clientCapabilities' => (object) []],
    ]];
    postJson('/wire/forge/mcp', $call, ['Authorization' => 'Bearer '.WireTestCase::token($desk->ada), 'Mcp-Protocol-Version' => '2026-07-28', 'Mcp-Method' => 'tools/call', 'Mcp-Name' => 'run-action'])->assertJsonPath('result.structuredContent.queued', true);
    expect(Origin::current())->toBeNull();
    Pest\Laravel\artisan('queue:work', ['--stop-when-empty' => true, '--queue' => 'default']);

    expect($desk->article->refresh()->getAttribute('featured'))->toBeTruthy()
        ->and(ActivityLogEntry::query()->whereNot('event', 'access_token_created')->pluck('origin')->all())->toHaveCount(1)
        ->and(ActivityLogEntry::query()->whereNot('event', 'access_token_created')->sole()->origin)->toMatchArray(['kind' => 'mcp', 'client' => 'A script']);
});

it("keeps no program for a change of the panel's own pages", function () {
    $desk = new Desk;
    actingAs($desk->ada)->from('/wire/forge/articles')->patch("/wire/forge/articles/{$desk->article->id}", ['title' => 'Owning', 'issue_id' => $desk->issue->id, 'author_id' => $desk->ada->id])->assertRedirect();

    expect(ActivityLogEntry::query()->sole()->origin)->toBeNull();
});
