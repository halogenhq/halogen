<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\PanelPage;
use Illuminate\Database\Eloquent\Model;

/**
 * What the queue keeps of a message for one user. The delivery words the rest in their language.
 *
 * @internal
 */
final readonly class Delivery
{
    /**
     * @param  string  $panel  Its ID.
     * @param  class-string<PanelPage|\Halogen\Resource<Model>>  $resource  The resource's or the page's.
     * @param  string|null  $tenant  The route key of the one that the message was posted under.
     */
    public function __construct(
        public string $panel,
        public string $resource,
        public string $type,
        public string $key,
        public ?string $tenant,
        public DiscussionReason $reason,
        public string $author,
        public string $excerpt,
        public int|string $user,
        public string $locale,
        public string $timezone,
    ) {}
}
