<?php

declare(strict_types=1);

namespace App\Events;

use App\Models\Post;
use App\Models\Publication;
use Halogen\Webhooks\SendsTenantWebhook;
use Illuminate\Foundation\Events\Dispatchable;

/** A post that every reader may see came out, or has its date, which the title's syndication partners hear of. */
final readonly class PostPublished implements SendsTenantWebhook
{
    use Dispatchable;

    public function __construct(public Post $post) {}

    public static function webhookName(): string
    {
        return 'post.published';
    }

    public static function webhookLabel(): string
    {
        return __('A post is published');
    }

    public function webhookTenant(): Publication
    {
        return $this->post->publication()->sole();
    }

    /** @return array<string, mixed> */
    public function webhookPayload(): array
    {
        return $this->post->summary();
    }
}
