<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Calendar extends WireObject
{
    public function __construct(
        public string $start,
        public Color|CustomColor|Absent $color = Absent::Property,
        public CalendarView|Absent $defaultView = Absent::Property,
        public string|Absent $end = Absent::Property,
        public string|Absent $title = Absent::Property,
        public bool|Absent $withoutMoves = Absent::Property,
        public bool|Absent $withoutTime = Absent::Property,
        public bool|Absent $withoutTimezone = Absent::Property,
    ) {}
}
