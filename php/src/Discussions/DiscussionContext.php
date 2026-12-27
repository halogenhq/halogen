<?php

declare(strict_types=1);

namespace Halogen\Discussions;

/**
 * What a discussion is about, and what one user may do in it. Each request and each delivery asks for it again.
 *
 * @internal
 */
final readonly class DiscussionContext
{
    /**
     * @param  string  $panel  Its path, such as `/admin`.
     * @param  string  $type  Where the records or the page are, such as `posts`.
     * @param  string  $key  The record's primary key. A page has its tenant's, or none.
     * @param  string  $link  The page that the user reads the discussion on.
     * @param  string  $url  Where its messages are.
     * @param  string|null  $channel  Null where no channel can name it.
     * @param  list<string>|null  $reads  The labels of the fields that the assistant reads here. Null where nobody asks it.
     */
    public function __construct(
        public string $panel,
        public string $type,
        public string $key,
        public string $title,
        public string $link,
        public string $url,
        public ?string $channel,
        public bool $canPost,
        public bool $canModerate,
        public ?array $reads = null,
    ) {}
}
