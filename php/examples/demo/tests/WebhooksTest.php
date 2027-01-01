<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Enums\SubscriberStatus;
use App\Enums\Visibility;
use App\Events\PostPublished;
use App\Events\PostWithdrawn;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Halogen\Network\Dns;
use Halogen\Webhooks\Endpoint;
use Halogen\Webhooks\SendEvent;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Queue;
use Illuminate\Support\Str;
use Illuminate\Testing\TestResponse;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('tells the partners of a title of the post that an editor publishes', function () {
    Http::fake(['*' => Http::response(status: 200)]);
    // A partner's host is looked up before it is called, which no fake answers.
    app()->instance(Dns::class, new class extends Dns
    {
        public function addresses(string $host): array
        {
            return ['93.184.215.14'];
        }
    });
    Endpoint::query()->update(['is_active' => false]);
    foreach (['forge' => 'https://digest.example/hooks', 'anvil' => 'https://solder.example/hooks'] as $slug => $url) {
        $title = Publication::query()->where('slug', $slug)->sole();
        Endpoint::query()->create(['tenant' => "Publication:{$title->id}", 'name' => 'Partner', 'url' => $url, 'events' => ['post.published'], 'secret' => 'a-secret-of-the-test']);
    }
    $draft = Post::query()->whereBelongsTo(magazine())->where('published', false)->where('stage', 'ready')->where('visibility', Visibility::Public)->firstOrFail();

    actingAs(persona(Role::Editor));
    post("/admin/forge/posts/{$draft->id}/actions/publish")->assertRedirect()->assertSessionHasNoErrors();

    Http::assertSentCount(1);
    Http::assertSent(fn (Request $call): bool => $call->url() === 'https://digest.example/hooks'
        && data_get($call->data(), 'type') === 'post.published'
        && data_get($call->data(), 'data.id') === $draft->id
        && data_get($call->data(), 'data.url') === url("/read/forge/{$draft->slug}"));
});

it('tells the partners only of the posts that everyone reads', function () {
    Queue::fake();
    $first = fn (bool $published, Visibility $visibility): Post => Post::query()->whereBelongsTo(magazine())->where('published', $published)->where('visibility', $visibility)->firstOrFail();

    $first(false, Visibility::Members)->forceFill(['published' => true])->save();
    $open = $first(true, Visibility::Public);
    $open->forceFill(['excerpt' => 'Another teaser'])->save();
    Queue::assertNotPushed(SendEvent::class);

    $open->forceFill(['visibility' => Visibility::Members])->save();
    TestCase::assertWebhookSent(PostWithdrawn::class);
    $open->forceFill(['visibility' => Visibility::Public])->save();
    TestCase::assertWebhookSent(PostPublished::class);
});

it('stops the newsletter to an address whose mail came back', function () {
    $titles = Publication::query()->get();
    foreach ($titles as $title) {
        Subscriber::query()->forceCreate(['publication_id' => $title->id, 'email' => 'reader@example.net', 'first_name' => 'Ann', 'status' => SubscriberStatus::Subscribed, 'interests' => [], 'locale' => 'en', 'source' => 'website']);
    }
    $bounce = ['type' => 'bounce', 'email' => 'reader@example.net', 'reason' => '550 No such mailbox'];
    $call = fn (string $signature): TestResponse => postJson('/webhooks/newsletter', $bounce, ['Signature' => $signature]);
    $bounced = fn (): int => Subscriber::query()->where('email', 'reader@example.net')->where('status', SubscriberStatus::Bounced)->count();

    $call(Str::repeat('0', 64))->assertServerError();
    expect($bounced())->toBe(0);
    $call(hash_hmac('sha256', json_encode($bounce, JSON_THROW_ON_ERROR), 'newsletter-secret'))->assertOk();
    expect($bounced())->toBe($titles->count());

    actAs(Role::Editor);
    $page = get('/admin/forge/operations/received-webhooks?search=reader@example.net')->assertOk();
    expect($page->inertiaProps('records.total'))->toBe(1)
        ->and($page->inertiaProps('records.data.0.sender'))->toBe('Newsletter provider')
        ->and($page->inertiaProps('records.data.0.event'))->toBe('bounce');
});
