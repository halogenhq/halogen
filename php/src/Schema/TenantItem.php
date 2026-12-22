<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class TenantItem extends WireObject
{
    public function __construct(
        public string $name,
        public string $url,
        public string|Absent $avatarUrl = Absent::Property,
    ) {}
}
