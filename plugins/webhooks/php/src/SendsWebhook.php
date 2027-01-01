<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use JsonSerializable;

/**
 * An event of the application that the panel's webhooks may receive. The application dispatches it as any event of its own,
 * and the plugin sends it once the transaction around it commits.
 */
interface SendsWebhook
{
    /** The type of the body, such as `post.published`. Receivers and the stored webhooks keep it, so don't change it. */
    public static function webhookName(): string;

    /** What the webhook's form calls it, such as "A post is published". */
    public static function webhookLabel(): string;

    /**
     * The data of the body.
     *
     * @return array<array-key, mixed>|JsonSerializable
     */
    public function webhookPayload(): array|JsonSerializable;
}
