<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DiscussionMessage extends WireObject
{
    public function __construct(
        public string $bodyHtml,
        public string $createdAt,
        public string $id,
        public DiscussionAnswer|Absent $answer = Absent::Property,
        public DiscussionUser|Absent $author = Absent::Property,
        public string|Absent $body = Absent::Property,
        public bool|Absent $canDelete = Absent::Property,
        public bool|Absent $canEdit = Absent::Property,
        public bool|Absent $deleted = Absent::Property,
        public string|Absent $editedAt = Absent::Property,
        public bool|Absent $isMuted = Absent::Property,
        public bool|Absent $isOwn = Absent::Property,
        public string|Absent $parentId = Absent::Property,
    ) {}
}
