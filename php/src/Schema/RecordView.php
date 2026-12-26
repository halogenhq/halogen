<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class RecordView extends WireObject
{
    /**
     * @param  Map<Map<string>>|Absent  $downloadUrls
     * @param  Map<string>  $entryUrls
     * @param  Map<Map<FileDetails>>|Absent  $fileDetails
     * @param  Map<Map<string>>|Absent  $fileUrls
     * @param  Map<EntryStates>|Absent  $lazyEntries
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent  $optionLabels
     */
    public function __construct(
        public Map $entryUrls,
        public ResourceRecord $record,
        public Resource $resource,
        public Map|Absent $downloadUrls = Absent::Property,
        public Map|Absent $fileDetails = Absent::Property,
        public Map|Absent $fileUrls = Absent::Property,
        public Map|Absent $lazyEntries = Absent::Property,
        public Map|Absent $optionLabels = Absent::Property,
    ) {}
}
