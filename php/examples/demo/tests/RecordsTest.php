<?php

declare(strict_types=1);

use App\Admin\Actions\Publish;
use App\Admin\Actions\PublishSelected;
use App\Admin\Actions\SharePreview;
use App\Admin\Actions\SyncPartnerFeed;
use App\Admin\Actions\UnsubscribeSelected;
use App\Admin\AgendaItemResource;
use App\Admin\DeliveryResource;
use App\Admin\PostResource;
use App\Admin\SubscriberResource;
use App\Enums\Role;
use App\Enums\Stage;
use App\Enums\SubscriberStatus;
use App\Models\AgendaItem;
use App\Models\Issue;
use App\Models\Meetup;
use App\Models\Post;
use App\Models\Subscriber;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\CurrentPanel;
use Halogen\Records\RecordValues;
use Halogen\Records\RunOutcome;
use Halogen\Records\UserRecords;
use Halogen\Schema\Outcome;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Http;
use Illuminate\Validation\ValidationException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;
use Symfony\Component\HttpKernel\Exception\HttpException;

use function Pest\Laravel\actingAs;

/*
 * The posts as code outside the panel's pages reaches them for a staff member: the same scope, policy, form and hooks, with a
 * refusal of its own for each reason.
 */

/**
 * @template TResult
 *
 * @param  Closure(): TResult  $run
 * @return TResult
 */
function inTheMagazine(Closure $run): mixed
{
    return app(CurrentTenant::class)->run('admin', magazine(), $run);
}

/** @return UserRecords<Post> */
function postsOf(Role $role): UserRecords
{
    return UserRecords::of(PostResource::class, persona($role), panel: 'admin');
}

/** @return list<string> The fields that the call refused. */
function refusedFields(Closure $call): array
{
    try {
        $call();
    } catch (ValidationException $invalid) {
        return array_keys($invalid->errors());
    }

    return [];
}

it("files a writer's post and never saves over another save", fn () => inTheMagazine(function () {
    $posts = postsOf(Role::Author);
    $posts->checkCreate(['title' => 'Pinning in practice']);
    expect(Post::query()->where('title', 'Pinning in practice')->exists())->toBeFalse();

    $filed = $posts->create(['title' => 'Pinning in practice']);
    $read = $posts->read($filed);
    expect($read->title)->toBe('Pinning in practice')
        ->and($read->key)->toBe((string) $filed->id)
        ->and($filed->user_id)->toBe(persona(Role::Author)->id)
        ->and($filed->publication_id)->toBe(magazine()->id);

    $posts->update($filed, ['title' => 'Pinning, in practice'], $read->version);
    foreach ([
        fn () => $posts->update($filed, ['title' => 'Pin'], $read->version),
        fn () => $posts->checkUpdate($filed, ['title' => 'Pin'], $read->version),
        fn () => $posts->delete($filed, $read->version),
        fn () => $posts->checkDelete($filed, $read->version),
    ] as $overtaken) {
        expect($overtaken)->toThrow(ConflictHttpException::class, 'The post has changed. Reload and try again.');
    }
    expect($posts->read($filed)->title)->toBe('Pinning, in practice');

    // Without a version, the save goes through whatever came before it.
    $posts->update($filed->id, ['title' => 'Pin']);
    $posts->delete((string) $filed->id, $posts->read($filed)->version);
    expect(fn () => $posts->read($filed))->toThrow(ModelNotFoundException::class);
}));

it('lists and reads the own posts of a writer alone', fn () => inTheMagazine(function () {
    $theirs = postsOf(Role::Editor)->create(['title' => "Arenas, the editor's cut"]);
    $posts = postsOf(Role::Author);
    foreach (['Arenas without tears', 'Arenas again', 'Arenas, once more'] as $title) {
        $posts->create(['title' => $title]);
    }
    $own = Post::query()->whereBelongsTo(magazine())->whereBelongsTo(persona(Role::Author))->pluck('title')->all();

    $page = $first = $posts->list(sort: 'title', perPage: 2);
    expect($first->records)->toHaveCount(2)
        ->and($first->count)->toBe(count($own))
        ->and($first->isCountCapped)->toBeFalse()
        ->and($first->records[0]->attributes)->toHaveKey('title', $first->records[0]->title);
    $listed = $page->records;
    while ($page->next !== null) {
        $page = $posts->list(cursor: $page->next);
        array_push($listed, ...$page->records);
    }
    expect(array_map(fn (RecordValues $post): string => $post->title, $listed))->toEqualCanonicalizing($own);

    expect(fn () => $posts->read($theirs))->toThrow(ModelNotFoundException::class)
        ->and(refusedFields(fn () => $posts->list(sort: 'fee')))->toBe(['sort'])
        ->and(refusedFields(fn () => $posts->list(search: 'Arenas', cursor: $first->next)))->toBe(['cursor'])
        ->and(refusedFields(fn () => postsOf(Role::Editor)->list(cursor: $first->next)))->toBe(['cursor']);
}));

it('says why it refuses, and writes nothing', fn () => inTheMagazine(function () {
    $live = postsOf(Role::Author)->create(['title' => 'Live']);
    postsOf(Role::Editor)->run(Publish::class, [$live]);
    $posts = postsOf(Role::Author);
    foreach ([fn () => $posts->checkDelete($live), fn () => $posts->delete($live)] as $delete) {
        expect($delete)->toThrow(AuthorizationException::class, 'Unpublish the post before deleting it');
    }

    expect(refusedFields(fn () => $posts->checkCreate(['title' => ''])))->toBe(['title'])
        ->and(refusedFields(fn () => $posts->create(['title' => ''])))->toBe(['title'])
        ->and(refusedFields(fn () => $posts->create(['title' => 'Paid', 'fee' => 900])))->toBe(['fee'])
        ->and(fn () => $posts->run(SyncPartnerFeed::class))->toThrow(AuthorizationException::class)
        ->and(fn () => $posts->run(PublishSelected::class))->toThrow(ValidationException::class)
        ->and(fn () => $posts->run(EditAction::class, [$live]))->toThrow(LogicException::class)
        ->and($live->refresh()->published)->toBeTrue();
}));

it('checks an action without running it, then runs it', fn () => inTheMagazine(function () {
    [$ready, $dropped] = array_map(fn (string $title): Post => postsOf(Role::Author)->create(['title' => $title]), ['Error handling, revisited', 'Abandoned']);
    $posts = postsOf(Role::Editor);
    $seen = $posts->read($ready)->version;

    $posts->checkRun(Publish::class, [$ready], version: $seen);
    expect(refusedFields(fn () => $posts->checkRun(Publish::class, [$ready], ['published_at' => '2018-01-01T00:00:00Z'], $seen)))->toBe(['published_at'])
        ->and($ready->refresh()->published)->toBeFalse();

    expect($posts->run(Publish::class, [$ready], version: $seen)->outcomes)->toEqual([new RunOutcome((string) $ready->id, Outcome::Succeeded, null)])
        ->and($ready->refresh()->stage)->toBe(Stage::Ready)
        ->and(fn () => $posts->run(Publish::class, [$dropped], version: 99))->toThrow(ConflictHttpException::class);

    // The published post stays, as the policy has it.
    $outcomes = $posts->run(DeleteBulkAction::class, [$ready, $dropped])->outcomes;
    expect(array_map(fn (RunOutcome $one): Outcome => $one->outcome, $outcomes))->toBe([Outcome::Rejected, Outcome::Succeeded])
        ->and($outcomes[0]->reason)->toBe('Unpublish the post before deleting it')
        ->and($outcomes[1]->reason)->toBeNull();
}));

it('runs an action on no record', fn () => inTheMagazine(function () {
    Http::fake(['*' => Http::response([['title' => 'From a partner', 'url' => 'https://example.com/partner']])]);
    postsOf(Role::Editor)->run(SyncPartnerFeed::class);

    expect(Post::query()->where('title', 'From a partner')->sole()->user_id)->toBe(persona(Role::Editor)->id);
}));

it('hands a queued action to the batch that it names', fn () => inTheMagazine(function () {
    $reader = Subscriber::query()->whereBelongsTo(magazine())->where('status', SubscriberStatus::Subscribed)->firstOrFail();
    $ran = UserRecords::of(SubscriberResource::class, persona(Role::Moderator))->run(UnsubscribeSelected::class, [$reader]);

    expect($ran->outcomes)->toBe([])
        ->and(Bus::findBatch((string) $ran->batch)?->finished())->toBeTrue()
        ->and($reader->refresh()->status)->toBe(SubscriberStatus::Unsubscribed);
}));

it("reaches a meetup's agenda under the meetup", fn () => inTheMagazine(function () {
    $meetup = Meetup::query()->where('title', 'WebAssembly beyond the browser')->firstOrFail();
    $agenda = UserRecords::of(AgendaItemResource::class, persona(Role::Editor), 'admin', $meetup);
    $slot = $agenda->create(['title' => 'Questions from the floor', 'starts_at' => '21:00', 'minutes' => 15]);

    expect($slot->meetup_id)->toBe($meetup->id)
        ->and($agenda->list(perPage: 50)->records)->toHaveCount(AgendaItem::query()->whereBelongsTo($meetup)->count())
        ->and(fn () => UserRecords::of(AgendaItemResource::class, persona(Role::Editor), 'admin')->list())->toThrow(LogicException::class, 'name it with `parent:`');
}));

it('reads a resource without pages as a script does', function () {
    $issue = Issue::query()->whereRelation('publication', 'slug', 'forge')->where('number', 4)->firstOrFail();
    $deliveries = UserRecords::of(DeliveryResource::class, persona(Role::Editor), 'admin');
    $report = ['issue_id' => $issue->id, 'delivered' => 120, 'opened' => 30, 'bounced' => 1];
    // An issue belongs to its title, so a report outside of one finds none.
    expect(fn () => $deliveries->create($report))->toThrow(ValidationException::class);

    inTheMagazine(function () use ($deliveries, $report) {
        expect($deliveries->read($deliveries->create($report))->attributes)->toEqualCanonicalizing($report);
    });
});

it("leaves the caller's own user, panel and tenant as they were", function () {
    $reader = persona(Role::Viewer);
    actingAs($reader, 'web');
    inTheMagazine(fn () => postsOf(Role::Editor)->list());

    expect(Auth::user()?->is($reader))->toBeTrue()
        ->and(CurrentPanel::id())->toBeNull()
        ->and(app(CurrentTenant::class)->get())->toBeNull()
        ->and(fn () => UserRecords::of(PostResource::class, $reader))->toThrow(LogicException::class, 'Outside a panel, name the one');
});

it('runs an action that reveals a value on the pages alone', function () {
    $draft = Post::query()->findOrFail(5);

    foreach (['checkRun', 'run'] as $call) {
        expect(fn () => inTheMagazine(fn () => postsOf(Role::Editor)->{$call}(SharePreview::class, [$draft])))
            ->toThrow(HttpException::class, "This action answers with values that only the panel's pages show: run it there.");
    }
    expect(DB::table('halogen_activity_log')->where('event', 'share-preview')->count())->toBe(0);
});
