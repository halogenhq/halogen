<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OptionForm extends WireObject
{
    /**
     * @param  Map<Map<string>>  $downloadUrls
     * @param  Map<Map<FileDetails>>|Absent  $fileDetails
     * @param  Map<Map<string>>  $fileUrls
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>  $optionLabels
     * @param  Map<mixed>|null|Absent  $record
     */
    public function __construct(
        public Map $downloadUrls,
        public Map $fileUrls,
        public Form $form,
        public string $heading,
        public Map $optionLabels,
        public string $resource,
        public string $resourceUrl,
        public Map|Absent $fileDetails = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Map|Absent|null $record = Absent::Property,
        public string|Absent $recordKey = Absent::Property,
    ) {}
}
