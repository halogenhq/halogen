<?php

declare(strict_types=1);

namespace Database\Seeders;

use App\Enums\SubscriberStatus;
use App\Enums\Visibility;
use App\Events\PostPublished;
use App\Events\PostWithdrawn;
use App\Models\Post;
use App\Models\Publication;
use App\Models\Subscriber;
use Halogen\Webhooks\Delivery;
use Halogen\Webhooks\DeliveryStatus;
use Halogen\Webhooks\Endpoint;
use Illuminate\Database\Seeder;
use Illuminate\Support\Facades\DB;
use Spatie\WebhookClient\Models\WebhookCall;

/**
 * The Forge's two syndication partners and The Anvil's one: Dev Digest heard of the last post, and Code Weekly went off with the
 * post before it, after its site had been down for two days. The newsletter's provider says that the mail of two readers came
 * back, and the queue was down for the second, so the magazine still writes to that address.
 */
final class WebhookSeeder extends Seeder
{
    use SeedsRecords;

    /** The seconds after the first try that each later one came. */
    private const array TRIES = [0, 10, 110, 1_110, 11_110];

    public function run(): void
    {
        $forge = $this->publication('forge');
        $published = fn (int $skipped): Post => Post::query()
            ->whereBelongsTo($forge)
            ->where('published', true)
            ->where('visibility', Visibility::Public)
            ->latest('published_at')
            ->skip($skipped)
            ->firstOrFail();

        $digest = $this->partner($forge, 'Dev Digest', 'https://hooks.devdigest.example/the-forge');
        $this->deliver($digest, '019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a01', $published(0), DeliveryStatus::Delivered, 200, '{"received":true}', [1]);

        $weekly = $this->partner($forge, 'Code Weekly', 'https://codeweekly.example/webhooks/the-forge');
        $last = $this->deliver($weekly, '019b2f6a-5e10-7c3a-9a41-6f2d0c8e2a02', $published(1), DeliveryStatus::Failed, 503, 'Service Unavailable', self::TRIES);
        $weekly->update([
            'is_active' => false,
            'failures' => 10,
            'failing_since' => $last->created_at->subDays(2),
            'disabled_at' => $last->finished_at,
        ]);

        $this->partner($this->publication('anvil'), 'Solder Weekly', 'https://solderweekly.example/hooks');
        $this->bounce($forge, SubscriberStatus::Bounced, 10);
        $this->bounce($forge, SubscriberStatus::Subscribed, 25, "the queue doesn't answer");
    }

    private function partner(Publication $publication, string $name, string $url): Endpoint
    {
        return Endpoint::query()->create([
            'tenant' => "Publication:{$publication->id}",
            'name' => $name,
            'url' => $url,
            'events' => [PostPublished::webhookName(), PostWithdrawn::webhookName()],
            'secret' => 'a-secret-of-the-seed',
            'created_at' => $this->at(-60, 3),
        ]);
    }

    /** @param non-empty-list<int> $tries The seconds after the post came out that each try came, all with the same answer. */
    private function deliver(Endpoint $endpoint, string $id, Post $post, DeliveryStatus $status, int $code, string $answer, array $tries): Delivery
    {
        $sent = $post->published_at ?? $post->created_at;
        DB::table('halogen_webhook_deliveries')->insert([
            'id' => $id,
            'endpoint_id' => $endpoint->id,
            'event' => PostPublished::webhookName(),
            'payload' => json_encode([
                'type' => PostPublished::webhookName(),
                'timestamp' => $sent->toIso8601ZuluString(),
                'data' => (new PostPublished($post))->webhookPayload(),
            ], JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE),
            'status' => $status,
            'attempts' => count($tries),
            'response_status' => $code,
            'created_at' => $sent,
            'finished_at' => $sent->clone()->addSeconds(max($tries)),
        ]);
        $delivery = Delivery::query()->whereKey($id)->sole();
        foreach ($tries as $index => $seconds) {
            $delivery->tries()->create([
                'number' => $index + 1,
                'response_status' => $code,
                'response_body' => $answer,
                'error' => $status === DeliveryStatus::Failed ? "HTTP {$code}" : null,
                'duration_ms' => 180,
                'created_at' => $sent->clone()->addSeconds($seconds),
            ]);
        }

        return $delivery;
    }

    private function bounce(Publication $publication, SubscriberStatus $status, int $minute, ?string $failure = null): void
    {
        $reader = Subscriber::query()->whereBelongsTo($publication)->where('status', $status)->oldest('id')->firstOrFail();
        WebhookCall::query()->create([
            'name' => 'newsletter',
            'url' => 'https://theforge.example/webhooks/newsletter',
            'headers' => [],
            'payload' => ['type' => 'bounce', 'email' => $reader->email, 'reason' => '550 No such mailbox'],
            'exception' => $failure === null ? null : ['code' => 0, 'message' => $failure, 'trace' => ''],
            'created_at' => $this->at(-1, 6, $minute),
            'updated_at' => $this->at(-1, 6, $minute),
        ]);
    }
}
