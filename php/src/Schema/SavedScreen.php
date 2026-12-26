<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SavedScreen extends WireObject
{
    public function __construct(
        public string $id,
        public string $title,
        public string $updatedAt,
        public string $url,
        public string|Absent $description = Absent::Property,
        public bool|Absent $isOwn = Absent::Property,
        public DiscussionUser|Absent $owner = Absent::Property,
        public bool|Absent $pinned = Absent::Property,
        public bool|Absent $shared = Absent::Property,
    ) {}
}
