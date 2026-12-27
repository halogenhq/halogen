<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class DevicesState extends WireObject
{
    /** @param list<Device>|Absent $items */
    public function __construct(
        public array|Absent $items = Absent::Property,
        public string|Absent $logoutUrl = Absent::Property,
        public int|Absent $more = Absent::Property,
    ) {}
}
