<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AccessTokenItem extends WireObject
{
    public function __construct(
        public string $createdAt,
        public string $expiresAt,
        public AiGrantSummary $grant,
        public string $id,
        public bool $isExpired,
        public string $name,
        public string|Absent $lastUsedAt = Absent::Property,
    ) {}
}
