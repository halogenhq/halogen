<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Device extends WireObject
{
    public function __construct(
        public bool $isCurrent,
        public string $lastActiveAt,
        public string|Absent $browser = Absent::Property,
        public string|Absent $ipAddress = Absent::Property,
        public DeviceKind|Absent $kind = Absent::Property,
        public string|Absent $system = Absent::Property,
    ) {}
}
