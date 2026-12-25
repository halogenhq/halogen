<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EntryAction extends WireObject implements SectionHeaderAction
{
    public function __construct(
        public Action $action,
        public RecordActionState|Absent $state = Absent::Property,
    ) {}
}
