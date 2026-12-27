<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\PanelPage;
use Illuminate\Database\Eloquent\Model;

/**
 * What the queue keeps of a question to the assistant. The job reads the rest under the asker's access at that time.
 *
 * @internal
 */
final readonly class AssistantQuestion
{
    /**
     * @param  string  $panel  Its ID.
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource
     * @param  string|null  $tenant  The route key of the one that the message was posted under.
     * @param  string  $answer  The ID of the answer that runs.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public string $type,
        public string $key,
        public ?string $tenant,
        public ?string $channel,
        public string $answer,
        public int|string $user,
        public string $locale,
        public string $timezone,
    ) {}
}
