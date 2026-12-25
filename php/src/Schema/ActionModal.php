<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActionModal extends WireObject
{
    /**
     * @param  Map<mixed>|Absent  $fill
     * @param  Map<RecordActionState>|Absent  $footerActions
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  Map<Map<list<IconElement>>|list<SelectOption>|string>|Absent  $optionLabels
     */
    public function __construct(
        public EntryStates|Absent $content = Absent::Property,
        public string|Absent $description = Absent::Property,
        public Map|Absent $fill = Absent::Property,
        public Map|Absent $footerActions = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public Map|Absent $optionLabels = Absent::Property,
    ) {}
}
