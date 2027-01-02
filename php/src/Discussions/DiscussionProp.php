<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Broadcasting\LiveListener;
use Halogen\Broadcasting\LivePages;
use Halogen\Schema\Absent;
use Halogen\Schema\BroadcastEvent;
use Halogen\Schema\Discussion;

/**
 * What a page holds of its discussion. The browser asks for the messages as the user opens it.
 *
 * @internal
 */
final readonly class DiscussionProp
{
    // In seconds, while no socket tells the page of a message.
    private const int POLLING = 10;

    public function __construct(private Messages $messages, private LivePages $live) {}

    /** @return array<string, mixed> */
    public function of(?DiscussionContext $context): array
    {
        if ($context === null) {
            return [];
        }
        $isLive = $context->channel !== null && $this->live->isConnected();
        $prop = fn (): Discussion => new Discussion(
            $context->url,
            canPost: $context->canPost ?: Absent::Property,
            latest: $this->messages->latest($context) ?? Absent::Property,
            pollingInterval: self::POLLING,
        );

        return ['discussion' => $isLive ? LivePages::live($prop, [new LiveListener($context->channel, BroadcastEvent::DiscussionChanged->value)], null) : $prop];
    }
}
