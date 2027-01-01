<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Webhooks\SendsWebhook;
use Illuminate\Foundation\Events\Dispatchable;

final readonly class PostPublished implements SendsWebhook
{
    use Dispatchable;

    public function __construct(private int $id, private string $title) {}

    public static function webhookName(): string
    {
        return 'post.published';
    }

    public static function webhookLabel(): string
    {
        return 'A post is published';
    }

    public function webhookPayload(): array
    {
        return ['title' => $this->title, 'id' => $this->id];
    }
}
