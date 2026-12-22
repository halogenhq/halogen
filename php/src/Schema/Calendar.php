<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class Calendar extends WireObject
{
    public function __construct(
        public string $start,
        public CalendarView|Absent $defaultView = Absent::Property,
        public string|Absent $end = Absent::Property,
        public string|Absent $title = Absent::Property,
        public bool|Absent $withoutMoves = Absent::Property,
        public bool|Absent $withoutTime = Absent::Property,
        public bool|Absent $withoutTimezone = Absent::Property,
    ) {}
}
