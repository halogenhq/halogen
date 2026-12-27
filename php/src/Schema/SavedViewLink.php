<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SavedViewLink extends WireObject
{
    public function __construct(
        public string $id,
        public bool $isOwn,
        public string $listLabel,
        public string $listUrl,
        public string $name,
        public TableState $state,
    ) {}
}
