<?php

declare(strict_types=1);

use Halogen\Collaboration\DraftChanged;
use Halogen\Collaboration\Drafts;
use Halogen\Collaboration\Yjs\Images;
use Halogen\Collaboration\Yjs\Update;
use Halogen\Events\RecordsChanged;
use Halogen\Files\Uploads;
use Halogen\Tests\BureauTestCase;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Bureau\Dispatch;
use Halogen\Tests\Fixtures\Bureau\DispatchResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\MigratedTables;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Storage;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\ExpectationFailedException;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(BureauTestCase::class);

/** @return array{Publication, Editor} */
function bureau(string $role = 'editor', string $name = 'Ada Lovelace', string $slug = 'forge'): array
{
    $publication = Publication::query()->where('slug', $slug)->first() ?? publication($slug);
    $editor = editor($publication);
    $editor->forceFill(['role' => $role, 'name' => $name])->save();
    switchTo($editor);

    return [$publication, $editor];
}

/** @param array<string, mixed> $attributes */
function dispatched(Publication $publication, array $attributes = []): Dispatch
{
    return Dispatch::query()->create(['publication_id' => $publication->id, 'headline' => 'Night train', ...$attributes])->refresh();
}

/** @return TestResponse<Response> */
function edits(Dispatch $dispatch, string $update, bool $isInitial = false, string $field = 'body'): TestResponse
{
    return postJson("/bureau/forge/dispatches/{$dispatch->id}/fields/{$field}/collaboration", ['update' => base64_encode($update), 'initial' => $isInitial], ['X-Socket-ID' => SOCKET]);
}

function typed(int $index): string
{
    return (string) base64_decode(textOf(data_get(json_decode((string) file_get_contents(dirname(__DIR__).'/Collaboration/yjs.json'), true), ['updates', $index])), true);
}

/** @return list<DraftChanged> */
function relayed(): array
{
    /** @var list<DraftChanged> */
    return Event::dispatched(DraftChanged::class)->flatten()->all();
}

it('starts a draft once, and merges what each editor writes', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication, ['body' => '<p>Saved</p>']);
    Event::fake([DraftChanged::class]);
    $path = "/bureau/forge/dispatches/{$dispatch->id}/fields/body/collaboration";

    getJson($path)->assertOk()->assertHeader('Cache-Control', 'no-store, private')->assertExactJson(['update' => null]);
    edits($dispatch, typed(1))->assertExactJson(['accepted' => false]);
    edits($dispatch, typed(0), isInitial: true)->assertExactJson(['accepted' => true]);
    edits($dispatch, typed(0), isInitial: true)->assertExactJson(['accepted' => false]);
    edits($dispatch, typed(1))->assertExactJson(['accepted' => true]);

    $state = Update::decode(typed(0))->merge(Update::decode(typed(1)));
    getJson($path)->assertExactJson(['update' => base64_encode($state->encode())]);
    getJson("{$path}?".http_build_query(['state_vector' => 'AQsM']))->assertOk();
    expect(relayed())->toHaveCount(2)
        ->and(relayed()[1]->broadcastWith())->toBe(['update' => base64_encode(Update::decode(typed(1))->encode())])
        ->and(relayed()[1]->socket)->toBe(SOCKET)
        ->and(relayed()[1]->broadcastOn()->name)->toBe("private-halogen-collaboration.bureau.forge.dispatches.{$dispatch->id}.body")
        ->and(Contract::problems('contract/v1/broadcast.schema.json#/$defs/CollaborationUpdated', json_decode((string) json_encode(relayed()[1]->broadcastWith()))))->toBe([])
        ->and($dispatch->refresh()->body)->toBe('<p>Saved</p>');
});

it('names an update that is too long to relay', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    Event::fake([DraftChanged::class]);
    $long = "\1\1\7\0\4\1\1b".chr(0xC0).chr(0x3E).str_repeat('a', 8000)."\0";
    edits($dispatch, $long, isInitial: true)->assertExactJson(['accepted' => true]);

    expect(relayed()[0]->broadcastWith())->toBe(['update' => null]);
});

it('refuses what is no update', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $path = "/bureau/forge/dispatches/{$dispatch->id}/fields/body/collaboration";

    foreach ([['update' => 'not base64!'], ['update' => base64_encode('no update')], ['update' => ['AAA=']], []] as $sent) {
        postJson($path, $sent)->assertUnprocessable();
    }
    getJson("{$path}?state_vector=!")->assertUnprocessable();
    getJson("{$path}?state_vector=".base64_encode("\5"))->assertUnprocessable();
    assertDatabaseCount(Drafts::TABLE, 0);
});

it('admits whoever could save the field now, to the draft and to its channel', function (Closure $arrange, int $status) {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $field = $arrange($dispatch) ?? 'body';
    assert(is_string($field));
    $path = "/bureau/forge/dispatches/{$dispatch->id}/fields/{$field}/collaboration";

    getJson($path)->assertStatus($status);
    edits($dispatch, typed(0), isInitial: true, field: $field)->assertStatus($status);
    subscribe("private-halogen-collaboration.bureau.forge.dispatches.{$dispatch->id}.{$field}", '/bureau/forge')->assertStatus($status === 200 ? 200 : 403);
    assertDatabaseCount(Drafts::TABLE, $status === 200 ? 1 : 0);
})->with([
    'an editor' => [fn (): null => null, 200],
    'a viewer' => [function (): void {
        bureau('viewer');
    }, 403],
    'a field that the record hides' => [function (Dispatch $dispatch): void {
        $dispatch->update(['status' => 'filed']);
    }, 403],
    'a field that each writes alone' => [fn (): string => 'memo', 404],
    'a field that does not exist' => [fn (): string => 'secret', 404],
    'a record outside the scope' => [function (Dispatch $dispatch): void {
        $dispatch->update(['is_secret' => true]);
    }, 404],
    'a record in the trash' => [function (Dispatch $dispatch): void {
        $dispatch->delete();
    }, 404],
    'another tenant\'s record' => [function (Dispatch $dispatch): void {
        $dispatch->update(['publication_id' => publication('courier')->id]);
    }, 404],
]);

it('signs no channel of another tenant or in another spelling', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    foreach (["halogen-collaboration.bureau.courier.dispatches.{$dispatch->id}.body", "halogen-collaboration.bureau.forge.dispatches.0{$dispatch->id}.body", "halogen-collaboration.bureau.forge.dispatches.{$dispatch->id}", "halogen-collaboration.bureau.forge.dispatches.{$dispatch->id}.body.x"] as $channel) {
        subscribe("private-{$channel}", '/bureau/forge')->assertForbidden();
    }
    subscribe("presence-halogen-collaboration.bureau.forge.dispatches.{$dispatch->id}.body", '/bureau/forge')->assertForbidden();
});

it('saves what the form sends, checked and sanitized, whatever the draft holds', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    edits($dispatch, typed(0), isInitial: true)->assertOk();
    patchJson("/bureau/forge/dispatches/{$dispatch->id}", ['headline' => 'Night train', 'body' => '<p>Mine</p><script>steal()</script>'])->assertRedirect();
    expect($dispatch->refresh()->body)->toBe('<p>Mine</p>');

    patchJson("/bureau/forge/dispatches/{$dispatch->id}", ['headline' => '', 'body' => '<p>Theirs</p>'])->assertJsonValidationErrors('headline');
    expect($dispatch->refresh()->body)->toBe('<p>Mine</p>');
});

describe('a file that an editor attaches', function () {
    /** The token of a file that the user of the request sent. */
    $attach = function (Dispatch $dispatch, string $field = 'body', int $status = 200): string {
        $answer = post("/bureau/forge/uploads?resource=dispatches&field={$field}&record={$dispatch->id}", ['file' => sent(png())], ['Accept' => 'application/json'])->assertStatus($status);

        return textOf($answer->json('token'));
    };

    it('is saved by any of them, and settles in the draft for all', function () use ($attach) {
        [$publication] = bureau();
        $dispatch = dispatched($publication);
        $token = $attach($dispatch);
        $state = Update::decode(typed(0))->merge(Update::decode(typed(2)));
        $with = Images::settle($state, ['from-a' => [$token, null]]) ?? throw new LogicException;
        edits($dispatch, $state->merge($with)->encode(), isInitial: true)->assertExactJson(['accepted' => true]);

        bureau(name: 'Grace Hopper');
        Event::fake([DraftChanged::class, RecordsChanged::class]);
        patchJson("/bureau/forge/dispatches/{$dispatch->id}", ['headline' => 'Night train', 'body' => "<p><img data-id=\"{$token}\"></p>"], ['X-Socket-ID' => SOCKET])->assertRedirect();

        $path = collect(Storage::disk('public')->allFiles('dispatches'))->sole();
        expect($dispatch->refresh()->body)->toContain($path)
            ->and(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->toBe([])
            ->and(relayed())->toHaveCount(1)
            ->and(relayed()[0]->socket)->toBeNull()
            ->and(base64_decode((string) relayed()[0]->updated->update, true))->toContain($path);
    });

    it('stays while its draft cannot settle', function () use ($attach) {
        [$publication] = bureau();
        $dispatch = dispatched($publication);
        $token = $attach($dispatch);
        edits($dispatch, typed(0), isInitial: true)->assertOk();
        DB::table(Drafts::TABLE)->update(['state' => 'AAAA']);
        patchJson("/bureau/forge/dispatches/{$dispatch->id}", ['headline' => 'Night train', 'body' => "<p><img data-id=\"{$token}\"></p>"])->assertRedirect();

        expect($dispatch->refresh()->body)->toContain('dispatches/')
            ->and(Storage::disk('local')->allFiles(Uploads::DIRECTORY))->not->toBe([]);
    });

    it('is good for its own document alone', function () use ($attach) {
        [$publication] = bureau();
        [$dispatch, $other] = [dispatched($publication), dispatched($publication)];
        $token = $attach($dispatch);
        foreach (["dispatches/{$other->id}" => 'body', "dispatches/{$dispatch->id}" => 'memo'] as $path => $field) {
            patchJson("/bureau/forge/{$path}", ['headline' => 'Night train', $field => "<p><img data-id=\"{$token}\"></p>"])->assertJsonValidationErrors($field);
        }
    });

    it('is refused where the user may not write the document', function () use ($attach) {
        [$publication] = bureau();
        $attach(dispatched($publication, ['status' => 'filed']), status: 403);
    });
});

it('prunes the drafts that nobody edited for the days that the panel keeps them', function () {
    [$publication] = bureau();
    [$old, $fresh] = [dispatched($publication), dispatched($publication)];
    edits($old, typed(0), isInitial: true)->assertOk();
    Date::setTestNow(now()->addDays(5));
    edits($fresh, typed(0), isInitial: true)->assertOk();
    Date::setTestNow(now()->addDays(3));
    Artisan::call('halogen:prune');

    expect(DB::table(Drafts::TABLE)->pluck('record_key')->all())->toBe([(string) $fresh->id]);
});

it('drafts through the test kit', function () {
    /** @var BureauTestCase $this */
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $kit = $this->panel('bureau', $publication)->resource(DispatchResource::class);
    $kit->draft($dispatch, 'body')->assertExactJson(['update' => null]);
    $kit->syncDraft($dispatch, 'body', typed(0), isInitial: true)->assertExactJson(['accepted' => true]);
    $kit->syncDraft($dispatch, 'body', typed(1))->assertExactJson(['accepted' => true]);
});

it('names a table that the database lacks', function () {
    BureauTestCase::assertPanelBoots('bureau');
    Schema::drop(Drafts::TABLE);
    MigratedTables::$paths = [];
    BureauTestCase::assertPanelBoots('bureau');
})->throws(ExpectationFailedException::class, 'halogen-collaboration-migrations');

it('neither waits for a save nor takes its toast', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    holdSession();

    edits($dispatch, typed(0), isInitial: true)->assertExactJson(['accepted' => true]);
    getJson("/bureau/forge/dispatches/{$dispatch->id}/fields/body/collaboration")->assertOk();
});
