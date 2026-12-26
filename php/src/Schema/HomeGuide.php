<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class HomeGuide extends WireObject
{
    public function __construct(
        public string $accessFile,
        public string $dashboardCommand,
        public string $docsUrl,
        public string $resourceCommand,
        public bool|Absent $isLocal = Absent::Property,
    ) {}
}
