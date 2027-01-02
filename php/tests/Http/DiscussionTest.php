<?php

declare(strict_types=1);

use Halogen\Discussions\DeliverMessage;
use Halogen\Discussions\DiscussionEmail;
use Halogen\Discussions\DiscussionReason;
use Halogen\Discussions\Messages;
use Halogen\Discussions\Mutes;
use Halogen\Discussions\SendDiscussionEmail;
use Halogen\Events\DiscussionChanged;
use Halogen\Tests\BureauTestCase;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Bureau\Dispatch;
use Halogen\Tests\Fixtures\Bureau\DispatchResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Mail;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\postJson;

uses(BureauTestCase::class);

function colleague(Publication $publication, string $role = 'editor', string $name = 'Grace Hopper'): Editor
{
    $editor = editor($publication);
    $editor->forceFill(['role' => $role, 'name' => $name])->save();

    return $editor;
}

function threadOf(Dispatch $dispatch): string
{
    return "/bureau/forge/dispatches/{$dispatch->id}/discussion";
}

/**
 * @param  list<mixed>  $mentions
 * @return TestResponse<Response>
 */
function says(string $path, string $body = 'Can I cut the intro?', array $mentions = [], ?string $to = null): TestResponse
{
    return postJson($path, ['body' => $body, 'mentions' => $mentions, 'parentId' => $to], ['X-Socket-ID' => SOCKET]);
}

/** @param TestResponse<Response> $answer */
function idOf(TestResponse $answer): string
{
    return textOf($answer->assertCreated()->json('message.id'));
}

/** @return list<string> */
function tellings(Editor $user): array
{
    return array_values(array_map(fn (mixed $title): string => textOf($title), $user->notifications()->get()->map(fn ($kept): mixed => data_get($kept, 'data.title'))->all()));
}

it('keeps the messages of a record, and shows each reader what is theirs', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    Event::fake([DiscussionChanged::class]);
    $first = says(threadOf($dispatch), "**Cut** it <b>now</b>\n\n<script>steal()</script> [x](javascript:steal())");
    $first->assertCreated()->assertHeader('Cache-Control', 'no-store, private');
    $id = idOf($first);
    expect(Contract::problems('contract/v1/broadcast.schema.json#/$defs/DiscussionPosted', json_decode((string) $first->getContent())))->toBe([])
        ->and($first->json('message.bodyHtml'))->toContain('<strong>Cut</strong>', '&lt;b&gt;now&lt;/b&gt;', '&lt;script&gt;')
        ->and($first->json('message.bodyHtml'))->not->toContain('javascript:', '<script>');

    Event::assertDispatched(DiscussionChanged::class, fn (DiscussionChanged $event): bool => $event->channel === "halogen.bureau.forge.dispatches.{$dispatch->id}" && $event->broadcastWith() === ['message' => $id] && $event->socket === SOCKET);
    getJson(threadOf($dispatch))->assertOk()->assertJsonPath('unread', 0)->assertJsonPath('canPost', true)->assertJsonPath('messages.0.isOwn', true)->assertJsonPath('messages.0.canEdit', true);

    bureau('viewer', 'Joan Clarke');
    $thread = getJson(threadOf($dispatch))->assertOk()->assertJsonPath('unread', 1)->assertJsonPath('messages.0.author.name', 'Ada Lovelace')
        ->assertJsonMissingPath('canPost')->assertJsonMissingPath('messages.0.isOwn')->assertJsonMissingPath('messages.0.body')->assertJsonMissingPath('messages.0.canEdit');
    expect(Contract::problems('contract/v1/pages.schema.json#/$defs/DiscussionThread', json_decode((string) $thread->getContent())))->toBe([])
        ->and((string) $thread->getContent())->not->toContain($ada->email);
    getJson(threadOf($dispatch).'?seen='.$id)->assertJsonPath('unread', 0);
});

it('hides the discussion with its record', function (Closure $arrange, int $reads, int $posts) {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $id = idOf(says(threadOf($dispatch)));
    $arrange($dispatch);

    getJson(threadOf($dispatch))->assertStatus($reads);
    getJson(threadOf($dispatch).'/mentions')->assertStatus($posts === 201 ? 200 : $posts);
    says(threadOf($dispatch))->assertStatus($posts);
    if ($posts !== 201) {
        patchJson(threadOf($dispatch)."/{$id}", ['body' => 'x'])->assertStatus($posts);
        deleteJson(threadOf($dispatch)."/{$id}")->assertStatus($posts);
    }
})->with([
    'an editor' => [fn (): null => null, 200, 201],
    'a viewer, whom the policy lets read alone' => [function (): void {
        bureau('viewer', 'Joan Clarke');
    }, 200, 403],
    'a user who may open neither page' => [function (): void {
        bureau('freelancer', 'Joan Clarke');
    }, 404, 404],
    'a record outside the scope' => [function (Dispatch $dispatch): void {
        $dispatch->update(['is_secret' => true]);
    }, 404, 404],
    'a record in the trash' => [function (Dispatch $dispatch): void {
        $dispatch->delete();
    }, 404, 404],
    'another tenant\'s record' => [function (Dispatch $dispatch): void {
        $dispatch->update(['publication_id' => publication('courier')->id]);
    }, 404, 404],
]);

it('threads replies one level deep, and refuses one to a message that is gone', function () {
    [$publication] = bureau();
    [$dispatch, $other] = [dispatched($publication), dispatched($publication)];
    $first = idOf(says(threadOf($dispatch)));
    $reply = idOf(says(threadOf($dispatch), to: $first));
    says(threadOf($dispatch), to: $reply)->assertCreated()->assertJsonPath('message.parentId', $first);
    says(threadOf($other), to: $first)->assertUnprocessable()->assertJsonPath('message', 'The message you\'re replying to was deleted');
    deleteJson(threadOf($dispatch)."/{$first}")->assertNoContent();
    says(threadOf($dispatch), to: $first)->assertUnprocessable();

    getJson(threadOf($dispatch))->assertJsonCount(3, 'messages')->assertJsonPath('messages.0.deleted', true)->assertJsonPath('messages.0.bodyHtml', '')->assertJsonMissingPath('messages.0.body');
});

it('lets an author change their own messages, and a moderator any', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $id = idOf(says(threadOf($dispatch)));
    bureau(name: 'Grace Hopper');
    patchJson(threadOf($dispatch)."/{$id}", ['body' => 'Mine'])->assertForbidden();
    deleteJson(threadOf($dispatch)."/{$id}")->assertForbidden();
    patchJson(threadOf(dispatched($publication))."/{$id}", ['body' => 'Mine'])->assertNotFound();

    switchTo($ada);
    patchJson(threadOf($dispatch)."/{$id}", ['body' => 'Cut it'])->assertOk()->assertJsonPath('message.body', 'Cut it');
    bureau('admin', 'Joan Clarke');
    getJson(threadOf($dispatch))->assertJsonPath('messages.0.canDelete', true)->assertJsonMissingPath('messages.0.isOwn');
    deleteJson(threadOf($dispatch)."/{$id}")->assertNoContent();
    patchJson(threadOf($dispatch)."/{$id}", ['body' => 'Back'])->assertNotFound();
    deleteJson(threadOf($dispatch)."/{$id}")->assertNotFound();
});

it('tells those alone who may read the record, and names the others back', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $grace = colleague($publication);
    $freelancer = colleague($publication, 'freelancer');
    $locked = colleague($publication, 'reader');
    $foreign = colleague(publication('courier'));
    Bus::fake([DeliverMessage::class]);

    $sent = [$grace->id, (string) $grace->id, $ada->id, $freelancer->id, $locked->id, $foreign->id, 999, 'x'];
    says(threadOf($dispatch), mentions: $sent)->assertCreated()->assertJsonPath('unnotified', [$freelancer->id, $locked->id, $foreign->id, 999, 'x']);

    BureauTestCase::assertDiscussionDelivered($grace, DiscussionReason::Mention);
    foreach ([$ada, $freelancer, $locked, $foreign] as $user) {
        BureauTestCase::assertDiscussionNotDelivered($user);
    }
    Bus::assertDispatchedTimes(DeliverMessage::class, 1);
    expect(DB::table(Messages::TABLE)->value('mentions'))->toBe("[{$grace->id}]");
});

it('asks as the user whom it mentions, whose scope may be another', function () {
    [$publication] = bureau('admin');
    $dispatch = dispatched($publication, ['is_secret' => true]);
    $grace = colleague($publication);
    $joan = colleague($publication, 'admin', 'Joan Clarke');

    says(threadOf($dispatch), mentions: [$grace->id, $joan->id])->assertCreated()->assertJsonPath('unnotified', [$grace->id]);
    getJson(threadOf($dispatch).'/mentions')->assertOk()->assertExactJson([['id' => $joan->id, 'name' => 'Joan Clarke']]);
});

it('searches the columns that the panel names, and never sends an address', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $grace = colleague($publication);
    colleague($publication, 'freelancer', 'Grace Kelly');
    colleague(publication('courier'), name: 'Grace Jones');

    getJson(threadOf($dispatch).'/mentions?search=grace')->assertExactJson([['id' => $grace->id, 'name' => 'Grace Hopper']]);
    getJson(threadOf($dispatch).'/mentions?search='.urlencode($grace->email))->assertExactJson([['id' => $grace->id, 'name' => 'Grace Hopper']]);
    getJson(threadOf($dispatch).'/mentions?search=gr%00ace')->assertExactJson([['id' => $grace->id, 'name' => 'Grace Hopper']]);
    getJson(threadOf($dispatch).'/mentions?search=%25')->assertExactJson([]);
    getJson(threadOf($dispatch).'/mentions?search='.str_repeat('a', 101))->assertUnprocessable();
});

it('tells a thread of a reply, and an edit of whom it adds', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $first = idOf(says(threadOf($dispatch)));
    [, $grace] = bureau(name: 'Grace Hopper');
    says(threadOf($dispatch), to: $first)->assertCreated();
    [, $joan] = bureau(name: 'Joan Clarke');
    $reply = idOf(says(threadOf($dispatch), mentions: [$grace->id], to: $first));

    expect(tellings($ada))->toEqualCanonicalizing(['Grace Hopper replied in Night train', 'Joan Clarke replied in Night train'])
        ->and(tellings($grace))->toBe(['Joan Clarke mentioned you in Night train'])
        ->and(tellings($joan))->toBe([]);

    patchJson(threadOf($dispatch)."/{$reply}", ['body' => 'Both of you', 'mentions' => [$grace->id, $ada->id]])->assertOk();
    expect(tellings($grace))->toHaveCount(1)->and(tellings($ada))->toHaveCount(3);
});

it('leaves out of a reply who muted the thread, and never out of a mention', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $asked = says(threadOf($dispatch))->assertJsonPath('message.isMuted', false);
    $first = idOf($asked);
    postJson(threadOf($dispatch)."/{$first}/mute")->assertNoContent();
    postJson(threadOf($dispatch)."/{$first}/mute")->assertNoContent();
    expect(DB::table(Mutes::TABLE)->count())->toBe(1);
    getJson(threadOf($dispatch))->assertJsonPath('messages.0.isMuted', true);

    [, $grace] = bureau(name: 'Grace Hopper');
    getJson(threadOf($dispatch))->assertJsonPath('messages.0.isMuted', false);
    $reply = idOf(says(threadOf($dispatch), to: $first)->assertJsonMissingPath('message.isMuted'));
    postJson(threadOf($dispatch)."/{$reply}/mute")->assertNotFound();
    expect(tellings($ada))->toBe([]);

    says(threadOf($dispatch), mentions: [$ada->id], to: $first)->assertCreated();
    expect(tellings($ada))->toBe(['Grace Hopper mentioned you in Night train']);

    bureau(name: 'Joan Clarke');
    actingAs($ada);
    deleteJson(threadOf($dispatch)."/{$first}/mute")->assertNoContent();
    expect(DB::table(Mutes::TABLE)->count())->toBe(0);
});

it('emails nobody who turned the emails off', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $grace = colleague($publication);
    DB::table(Mutes::TABLE)->insert(['id' => '01ARZ3NDEKTSV4RRFFQ69G5FAV', 'panel' => '/bureau', 'user_id' => $grace->id, 'thread_id' => null, 'created_at' => now()]);
    Mail::fake();
    says(threadOf($dispatch), mentions: [$grace->id])->assertCreated();

    Mail::assertNothingSent();
    expect(tellings($grace))->toBe(['Ada Lovelace mentioned you in Night train']);
});

it('delivers to whoever may still read it, in their session and not the author\'s', function () {
    [$publication] = bureau();
    [$dispatch, $gone] = [dispatched($publication), dispatched($publication)];
    [$grace, $left, $demoted] = [colleague($publication), colleague($publication), colleague($publication)];
    config(['queue.default' => 'database']);
    Event::fake([DiscussionChanged::class]);
    says(threadOf($dispatch), "@Grace\n\n[sign in](https://evil.test) ".str_repeat('a', 200), [$grace->id, $left->id, $demoted->id])->assertCreated()->assertJsonPath('unnotified', []);
    says(threadOf($gone), mentions: [$grace->id])->assertCreated();
    $left->publications()->detach();
    $demoted->forceFill(['role' => 'freelancer'])->save();
    $gone->update(['is_secret' => true]);
    Mail::fake();
    Artisan::call('queue:work', ['--stop-when-empty' => true, '--sleep' => 0, '--memory' => 4096]);

    expect(tellings($grace))->toBe(['Ada Lovelace mentioned you in Night train'])
        ->and(tellings($left))->toBe([])->and(tellings($demoted))->toBe([])
        ->and(DB::table('jobs')->count())->toBe(0);
    $kept = $grace->notifications()->sole();
    expect(data_get($kept, 'data.body'))->toHaveLength(141)->and(json_encode($kept->getAttribute('data')))->toContain("dispatches\\/{$dispatch->id}\\/edit");
    Mail::assertSentTimes(DiscussionEmail::class, 1);
    Mail::assertSent(DiscussionEmail::class, function (DiscussionEmail $mail) use ($grace): bool {
        $mail->assertHasSubject('Ada Lovelace mentioned you in Night train')->assertSeeInHtml('[sign in](https://evil.test)')->assertDontSeeInHtml('href="https://evil.test"', false)->assertSeeInText('You get this email because');

        return $mail->hasTo($grace->email);
    });
});

it('emails for the reasons that the panel names, unless access went meanwhile', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $first = idOf(says(threadOf($dispatch)));
    [, $grace] = bureau(name: 'Grace Hopper');
    Bus::fake([SendDiscussionEmail::class]);
    Mail::fake();
    says(threadOf($dispatch), to: $first)->assertCreated();
    Bus::assertNotDispatched(SendDiscussionEmail::class);

    says(threadOf($dispatch), mentions: [$ada->id])->assertCreated();
    Bus::assertDispatchedTimes(SendDiscussionEmail::class, 1);
    $job = Bus::dispatched(SendDiscussionEmail::class)->first();
    assert($job instanceof SendDiscussionEmail);
    $ada->forceFill(['role' => 'freelancer'])->save();
    app()->call([$job, 'handle']);
    Mail::assertNothingSent();
    expect(auth()->id())->toBe($grace->id);
});

it('checks what it takes', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    says(threadOf($dispatch), ' ')->assertJsonValidationErrors('body');
    says(threadOf($dispatch), str_repeat('a', 10_001))->assertJsonValidationErrors('body');
    postJson(threadOf($dispatch), ['body' => 'x', 'mentions' => ['a' => 1]])->assertJsonValidationErrors('mentions');
    postJson(threadOf($dispatch), ['body' => ['x']])->assertJsonValidationErrors('body');
    getJson(threadOf($dispatch).'?before='.str_repeat('a', 27))->assertJsonValidationErrors('before');
});

it('takes 30 posts and edits a minute', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $id = idOf(says(threadOf($dispatch)));
    foreach (range(1, 14) as $ignored) {
        says(threadOf(dispatched($publication)))->assertCreated();
        patchJson(threadOf($dispatch)."/{$id}", ['body' => 'x'])->assertOk();
    }
    says(threadOf($dispatch))->assertCreated();
    says(threadOf($dispatch))->assertTooManyRequests()->assertHeader('Retry-After');
    patchJson(threadOf($dispatch)."/{$id}", ['body' => 'x'])->assertTooManyRequests();
    getJson(threadOf($dispatch))->assertOk();
});

it('reads 50 messages at a time', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $ids = array_map(fn (int $at): string => sprintf('01J0000000000000000000%04d', $at), range(1, 60));
    DB::table(Messages::TABLE)->insert(array_map(fn (string $id): array => ['id' => $id, 'panel' => '/bureau', 'context_type' => 'dispatches', 'context_key' => (string) $dispatch->id, 'user_id' => $ada->id, 'body' => 'x', 'mentions' => '[]', 'created_at' => now()], $ids));

    getJson(threadOf($dispatch))->assertJsonCount(50, 'messages')->assertJsonPath('messages.0.id', $ids[10])->assertJsonPath('before', $ids[10]);
    getJson(threadOf($dispatch)."?before={$ids[10]}")->assertJsonCount(10, 'messages')->assertJsonMissingPath('before');
});

it('tells the pages of the record where its discussion is', function () {
    [$publication] = bureau('admin');
    $dispatch = dispatched($publication);
    $id = idOf(says(threadOf($dispatch)));
    foreach (['' => 'ResourcesViewProps', '/edit' => 'ResourcesEditProps'] as $page => $props) {
        $page = get("/bureau/forge/dispatches/{$dispatch->id}{$page}")->assertOk();
        expect(wire(propsOf($page, $props))['discussion'] ?? null)->toEqual(['url' => threadOf($dispatch), 'canPost' => true, 'latest' => $id, 'pollingInterval' => 10])
            ->and(data_get(wire(pageOf($page)), 'liveProps.discussion.listeners.0'))->toEqual(['channel' => ['name' => "halogen.bureau.forge.dispatches.{$dispatch->id}", 'type' => 'private'], 'events' => ['DiscussionChanged']]);
    }
    config(['broadcasting.default' => 'log']);
    expect(data_get(wire(propsOf(get("/bureau/forge/dispatches/{$dispatch->id}"), 'ResourcesViewProps')), 'discussion.pollingInterval'))->toBe(10);
});

describe('a page\'s discussion', function () {
    it('is each tenant\'s own, and open to whoever opens the page', function () {
        [$publication] = bureau();
        $courier = publication('courier');
        $id = idOf(says('/bureau/forge/wire/discussion'));
        expect(DB::table(Messages::TABLE)->value('context_key'))->toBe((string) $publication->id)
            ->and(data_get(wire(propsOf(get('/bureau/forge/wire')->assertOk(), 'PagesShowProps')), 'discussion'))->toEqual(['url' => '/bureau/forge/wire/discussion', 'canPost' => true, 'latest' => $id, 'pollingInterval' => 10]);
        subscribe('private-halogen.bureau.forge.wire', '/bureau/forge')->assertOk();
        subscribe('private-halogen.bureau.courier.wire', '/bureau/forge')->assertForbidden();

        bureau(name: 'Grace Hopper', slug: $courier->slug);
        getJson('/bureau/courier/wire/discussion')->assertOk()->assertJsonCount(0, 'messages');
        getJson('/bureau/forge/wire/discussion')->assertNotFound();
        patchJson("/bureau/courier/wire/discussion/{$id}", ['body' => 'x'])->assertNotFound();

        bureau('freelancer', 'Joan Clarke');
        getJson('/bureau/forge/wire/discussion')->assertForbidden();
        subscribe('private-halogen.bureau.forge.wire', '/bureau/forge')->assertForbidden();
    });

    it('has the moderators that the page names, and tells those who open it', function () {
        [$publication, $ada] = bureau();
        $id = idOf(says('/bureau/forge/wire/discussion'));
        bureau('admin', 'Joan Clarke');
        says('/bureau/forge/wire/discussion', mentions: [$ada->id, colleague($publication, 'freelancer')->id])->assertCreated()->assertJsonCount(1, 'unnotified');
        deleteJson("/bureau/forge/wire/discussion/{$id}")->assertNoContent();
        expect(tellings($ada))->toBe(['Joan Clarke mentioned you in Wire']);
    });
});

it('forgets the discussions of the records that are gone', function () {
    [$publication] = bureau();
    [$gone, $trashed, $kept] = [dispatched($publication), dispatched($publication), dispatched($publication, ['is_secret' => false])];
    foreach ([$gone, $trashed, $kept] as $dispatch) {
        says(threadOf($dispatch))->assertCreated();
    }
    says('/bureau/forge/wire/discussion')->assertCreated();
    $gone->forceDelete();
    $trashed->delete();
    Artisan::call('halogen:prune');

    expect(DB::table(Messages::TABLE)->where('context_type', 'dispatches')->orderBy('id')->pluck('context_key')->all())->toBe([(string) $trashed->id, (string) $kept->id])
        ->and(DB::table(Messages::TABLE)->where('context_type', 'wire')->count())->toBe(1);
});

it('keeps the messages of an account that is gone', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    says(threadOf($dispatch))->assertCreated();
    bureau(name: 'Grace Hopper');
    $ada->publications()->detach();
    $ada->delete();

    getJson(threadOf($dispatch))->assertOk()->assertJsonPath('unread', 1)->assertJsonMissingPath('messages.0.author')->assertJsonMissingPath('messages.0.isOwn');
});

it('asks for the access again as it writes', function () {
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $asked = 0;
    Gate::after(function (mixed $user, string $ability) use ($dispatch, &$asked): void {
        // The post was let in, and the record leaves the scope before it writes.
        if ($ability === 'discuss' && $asked++ === 0) {
            DB::table('dispatches')->where('id', $dispatch->id)->update(['is_secret' => true]);
        }
    });
    says(threadOf($dispatch))->assertNotFound();
    expect(DB::table(Messages::TABLE)->count())->toBe(0);
});

it('posts through the test kit', function () {
    /** @var BureauTestCase $this */
    [$publication] = bureau();
    $dispatch = dispatched($publication);
    $grace = colleague($publication);
    $kit = $this->panel('bureau', $publication)->resource(DispatchResource::class);
    $id = idOf($kit->postMessage($dispatch, 'Hello', [$grace])->assertJsonPath('unnotified', []));
    $kit->postMessage($dispatch, 'Again', replyTo: $id)->assertCreated();
    $kit->discussion($dispatch)->assertOk()->assertJsonCount(2, 'messages');
});

it('words what it tells in the language of each reader', function () {
    [$publication, $ada] = bureau();
    $dispatch = dispatched($publication);
    $grace = colleague($publication);
    $grace->forceFill(['locale' => 'vi'])->save();
    Mail::fake();
    says(threadOf($dispatch), mentions: [$grace->id])->assertCreated();

    expect(tellings($grace))->toBe(['Ada Lovelace đã nhắc tới bạn trong Night train'])
        ->and(app()->getLocale())->toBe('en');
    Mail::assertSent(DiscussionEmail::class, fn (DiscussionEmail $mail): bool => $mail->title === 'Ada Lovelace đã nhắc tới bạn trong Night train');
});

it('neither waits for a save nor takes its toast', function () {
    [$publication] = bureau();
    $path = threadOf(dispatched($publication));
    holdSession();

    $id = idOf(says($path));
    patchJson("{$path}/{$id}", ['body' => 'Done'])->assertOk();
    getJson($path)->assertOk();
    getJson("{$path}/mentions")->assertOk();
    deleteJson("{$path}/{$id}")->assertNoContent();
});

it('finds a colleague whatever the case and the accents of their name', function (string $search) {
    [$publication] = bureau();
    $colleague = colleague($publication, name: 'Nguyễn Thị Søren');

    getJson(threadOf(dispatched($publication)).'/mentions?'.http_build_query(['search' => $search]))->assertExactJson([['id' => $colleague->id, 'name' => 'Nguyễn Thị Søren']]);
})->with(['nguyen', 'NGUYỄN', "Nguye\u{0302}\u{0303}n", 'soren']);
