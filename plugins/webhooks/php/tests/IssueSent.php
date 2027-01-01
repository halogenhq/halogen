<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Webhooks\SendsTenantWebhook;
use Illuminate\Foundation\Events\Dispatchable;

final readonly class IssueSent implements SendsTenantWebhook
{
    use Dispatchable;

    public function __construct(private Publication $publication) {}

    public static function webhookName(): string
    {
        return 'issue.sent';
    }

    public static function webhookLabel(): string
    {
        return 'An issue is sent';
    }

    public function webhookTenant(): Publication
    {
        return $this->publication;
    }

    public function webhookPayload(): array
    {
        return ['publication' => $this->publication->name];
    }
}
