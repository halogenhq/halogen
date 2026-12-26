<?php

declare(strict_types=1);

use App\Admin\IssueResource;
use App\Admin\PostResource;
use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Issue;
use App\Models\Post;
use App\Models\User;
use Halogen\Discussions\DiscussionEmail;
use Halogen\Discussions\DiscussionReason;
use Halogen\Testing\ResourceTester;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Mail;
use Tests\TestCase;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;

/** Bao's post, which Minh reviews. */
function inReview(): Post
{
    return Post::query()->forceCreate([
        'publication_id' => magazine()->id,
        'user_id' => persona(Role::Contributor)->id,
        'reviewer_id' => persona(Role::Editor)->id,
        'title' => 'Components at the edge, in review',
        'slug' => 'components-at-the-edge-in-review',
        'stage' => Stage::InReview,
        'content' => '<p>Begin small.</p>',
    ])->refresh();
}

function posts(TestCase $test): ResourceTester
{
    return $test->panel(tenant: magazine())->resource(PostResource::class);
}

/** @return array{mixed, mixed} The title and the link of the one message under the user's bell. */
function belled(User $user): array
{
    $message = $user->notifications()->sole()->data;

    return [data_get($message, 'title'), data_get($message, 'actions.0.url')];
}

it('keeps a writer\'s review thread between them and the editors', function () {
    /** @var TestCase $this */
    $post = inReview();
    actAs(Role::Contributor);
    posts($this)->postMessage($post, 'Can I cut the cold-start numbers?')->assertCreated()->assertJsonPath('message.isOwn', true);
    posts($this)->discussion($post)->assertOk()->assertJsonPath('canPost', true)->assertJsonPath('messages.0.bodyHtml', "<p>Can I cut the cold-start numbers?</p>\n");

    actAs(Role::Author);
    posts($this)->discussion($post)->assertNotFound();
    posts($this)->postMessage($post, 'Hello?')->assertNotFound();
});

it('lets the board read the thread, and write nothing in it', function () {
    /** @var TestCase $this */
    $post = inReview();
    actAs(Role::Viewer);
    posts($this)->discussion($post)->assertOk()->assertJsonMissingPath('canPost');
    posts($this)->postMessage($post, 'Looks good')->assertForbidden();
    getJson("/admin/forge/posts/{$post->id}/discussion/mentions")->assertForbidden();
});

it('links each reader to the page that they reach the post through, in their language', function () {
    /** @var TestCase $this */
    $post = inReview();
    [$bao, $linh] = [persona(Role::Contributor), persona(Role::Admin)];
    $bao->forceFill(['locale' => 'vi'])->save();
    $linh->forceFill(['locale' => 'en'])->save();
    Mail::fake();
    actAs(Role::Editor);
    posts($this)->postMessage($post, '@Bao, @Linh: the benchmarks stay.', [$bao, $linh])->assertCreated()->assertJsonPath('unnotified', []);

    expect(belled($bao)[0])->toEndWith("đã nhắc tới bạn trong {$post->title}")
        ->and(belled($bao)[1])->toEndWith("/admin/forge/posts/{$post->id}/edit")
        ->and(belled($linh)[0])->toEndWith("mentioned you in {$post->title}")
        ->and(belled($linh)[1])->toEndWith("/admin/forge/posts/{$post->id}");
    Mail::assertSent(DiscussionEmail::class, fn (DiscussionEmail $mail): bool => $mail->hasTo($bao->email));
    Mail::assertSent(DiscussionEmail::class, fn (DiscussionEmail $mail): bool => $mail->hasTo($linh->email));
});

it('tells a thread of a reply under the bell alone', function () {
    /** @var TestCase $this */
    $post = inReview();
    actAs(Role::Contributor);
    $asked = posts($this)->postMessage($post, 'Can I cut the benchmarks?')->assertCreated()->json('message.id');
    assert(is_string($asked));
    Bus::fake();
    actAs(Role::Editor);
    posts($this)->postMessage($post, 'Keep them. @Linh, shall we cut the intro instead?', [persona(Role::Admin)], $asked)->assertCreated();

    TestCase::assertDiscussionDelivered(persona(Role::Contributor), DiscussionReason::Reply);
    TestCase::assertDiscussionDelivered(persona(Role::Admin), DiscussionReason::Mention);
    TestCase::assertDiscussionNotDelivered(persona(Role::Editor));
});

it('shows the discussion on the post\'s pages', function () {
    $post = inReview();
    actAs(Role::Contributor);
    expect(get("/admin/forge/posts/{$post->id}/edit")->assertOk()->inertiaProps('discussion'))->toMatchArray(['url' => "/admin/forge/posts/{$post->id}/discussion", 'canPost' => true, 'pollingInterval' => 10]);
});

it('plans an issue in its thread', function () {
    /** @var TestCase $this */
    actAs(Role::Editor);
    $issue = Issue::query()->whereBelongsTo(magazine())->orderBy('id')->firstOrFail();
    $issues = $this->panel(tenant: magazine())->resource(IssueResource::class);
    $issues->postMessage($issue, 'Lead with the WebAssembly piece?')->assertCreated();
    $issues->discussion($issue)->assertOk()->assertJsonPath('messages.0.isOwn', true);
});

it('seeds the thread in which the desk cut an intro', function () {
    /** @var TestCase $this */
    $post = Post::query()->where('title', 'WebAssembly components in practice')->firstOrFail();
    actAs(Role::Editor);
    posts($this)->discussion($post)->assertOk()->assertJsonCount(3, 'messages')->assertJsonPath('messages.1.isOwn', true);
});

describe('an article that two write', function () {
    $begin = (string) base64_decode('AQMBAAcBB2RlZmF1bHQDCXBhcmFncmFwaAcAAQAGBAABAQxCZWdpbiBzbWFsbC4A', true);

    it('merges in a draft, and saves what the form sends', function () use ($begin) {
        /** @var TestCase $this */
        $post = inReview();
        actAs(Role::Contributor);
        posts($this)->syncDraft($post, 'content', $begin, isInitial: true)->assertExactJson(['accepted' => true]);
        actAs(Role::Editor);
        posts($this)->draft($post, 'content')->assertOk()->assertJsonPath('update', base64_encode($begin));
        expect($post->refresh()->content)->toBe('<p>Begin small.</p>');

        $values = get("/admin/forge/posts/{$post->id}/edit")->inertiaProps('record');
        assert(is_array($values));
        patchJson("/admin/forge/posts/{$post->id}", [...$values, 'content' => '<p>Measure first.</p><script>steal()</script>'])->assertRedirect();
        expect($post->refresh()->content)->toBe('<p>Measure first.</p>');
    });

    it('closes once the post is Ready, and never opens to who may not edit it', function () use ($begin) {
        /** @var TestCase $this */
        $post = inReview();
        actAs(Role::Viewer);
        posts($this)->draft($post, 'content')->assertForbidden();
        actAs(Role::Author);
        posts($this)->draft($post, 'content')->assertNotFound();
        actAs(Role::Editor);
        $post->forceFill(['stage' => Stage::Ready])->save();
        posts($this)->syncDraft($post, 'content', $begin, isInitial: true)->assertForbidden();
    });
});
