<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityOrigin extends WireObject
{
    public function __construct(
        public ActivityOriginKind $kind,
        public string|Absent $client = Absent::Property,
        public string|Absent $conversation = Absent::Property,
        public string|Absent $impersonator = Absent::Property,
    ) {}
}
