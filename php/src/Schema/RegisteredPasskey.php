<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RegisteredPasskey extends WireObject
{
    public function __construct(
        public string $createdAt,
        public string $id,
        public string $name,
        public string|Absent $lastUsedAt = Absent::Property,
    ) {}
}
