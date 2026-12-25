<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActivityEntry extends WireObject
{
    /** @param  list<ActivityChange>  $changes */
    public function __construct(
        public array $changes,
        public string $createdAt,
        public string $event,
        public string $id,
        public ActivityKind $kind,
        public string $label,
        public PanelUser|Absent $actor = Absent::Property,
        public int|Absent $batchSize = Absent::Property,
        public ActivityOrigin|Absent $origin = Absent::Property,
        public string|Absent $recordKey = Absent::Property,
        public string|Absent $recordUrl = Absent::Property,
        public string|Absent $resource = Absent::Property,
        public string|Absent $resourceLabel = Absent::Property,
        public string|Absent $restoreUrl = Absent::Property,
        public ActivityRestoredFrom|Absent $restoredFrom = Absent::Property,
    ) {}
}
