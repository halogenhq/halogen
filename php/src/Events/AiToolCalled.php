<?php

declare(strict_types=1);

namespace Halogen\Events;

/** An AI client or the panel's assistant called one of the panel's tools. It never holds what the call sent or what it read. */
final readonly class AiToolCalled
{
    /**
     * @param  int|string|null  $actor  The user whom the call acted as.
     * @param  Origin|null  $origin  The AI client with its token, or the assistant with its conversation.
     * @param  int|string|null  $tenant  The key of the one that the call ran under.
     * @param  string  $tool  Its wire name, such as `list-records`.
     * @param  string|null  $resource  The slug of the one that the call named, which is null for a tool over several.
     * @param  int  $records  How many it read or wrote, or asks to write.
     */
    public function __construct(
        public string $panel,
        public int|string|null $actor,
        public ?Origin $origin,
        public int|string|null $tenant,
        public string $tool,
        public ?string $resource,
        public int $records,
        public AiToolOutcome $outcome,
    ) {}
}
