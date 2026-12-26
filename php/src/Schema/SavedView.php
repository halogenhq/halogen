<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SavedView extends WireObject
{
    public function __construct(
        public string $id,
        public bool $isDefault,
        public bool $isOwn,
        public string $name,
        public bool $shared,
        public TableState $state,
    ) {}
}
