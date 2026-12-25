<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Flash extends WireObject
{
    /**
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<string>|Absent  $recoveryCodes
     * @param  list<Notification>|Absent  $toasts
     */
    public function __construct(
        public Conflict|Absent $conflict = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public string|Absent $openUrl = Absent::Property,
        public SelectOption|Absent $option = Absent::Property,
        public array|Absent $recoveryCodes = Absent::Property,
        public array|Absent $toasts = Absent::Property,
        public UndoneCall|Absent $undone = Absent::Property,
    ) {}
}
