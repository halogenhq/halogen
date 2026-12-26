<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Proposal extends WireObject
{
    /**
     * @param  list<ActivityChange>|Absent  $changes
     * @param  Map<list<IconElement>>|Absent  $iconNodes
     * @param  list<ProposalInput>|Absent  $input
     * @param  list<ProposalRecord>  $records
     */
    public function __construct(
        public string $expiresAt,
        public string $label,
        public array $records,
        public string $summary,
        public array|Absent $changes = Absent::Property,
        public int|Absent $count = Absent::Property,
        public bool|Absent $destructive = Absent::Property,
        public Map|Absent $iconNodes = Absent::Property,
        public array|Absent $input = Absent::Property,
        public bool|Absent $undoable = Absent::Property,
    ) {}
}
