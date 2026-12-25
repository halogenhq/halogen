<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ToolSummary extends WireObject implements ToolOutput
{
    /** @param  list<ProposalRecord>|Absent  $records */
    public function __construct(
        public string $summary,
        public Notification|Absent $notification = Absent::Property,
        public array|Absent $records = Absent::Property,
        public ToolUndo|Absent $undo = Absent::Property,
        public UndoneRun|Absent $undone = Absent::Property,
    ) {}
}
