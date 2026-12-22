<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class SavedView extends WireObject
{
    public function __construct(
        public string $id,
        public string $name,
        public TableState $state,
        public bool $shared,
        public bool $isDefault,
        public bool $isOwn,
    ) {}
}
