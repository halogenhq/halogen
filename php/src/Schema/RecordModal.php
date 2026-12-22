<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class RecordModal extends WireObject
{
    /**
     * @param  Map<Map<string>>  $downloadUrls
     * @param  Map<Map<string>>  $fileUrls
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>  $optionLabels
     */
    public function __construct(
        public Map $downloadUrls,
        public Map $fileUrls,
        public Map $optionLabels,
        public Form|Absent $lockedForm = Absent::Property,
        public ResourceRecord|Absent $record = Absent::Property,
    ) {}
}
