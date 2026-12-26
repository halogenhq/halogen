<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Icons\IconDrawings;
use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\Proposal as Schema;
use Halogen\Schema\ProposalInput;
use Halogen\Schema\ProposalRecord;

/**
 * What a proposal writes, in the panel's words.
 *
 * @internal
 */
final readonly class Writes
{
    /**
     * @param  list<ProposalRecord>  $records  The first of them, by title.
     * @param  int  $count  How many records it writes.
     * @param  list<ActivityChange>  $changes  What a save changes, as the user sees the fields.
     * @param  list<ProposalInput>  $input  What an action runs with, or what a form takes beside the record's fields.
     * @param  bool|null  $isUndoable  Null for a create and a save.
     */
    public function __construct(
        public string $label,
        public string $summary,
        public array $records = [],
        public int $count = 0,
        public array $changes = [],
        public array $input = [],
        public bool $isDestructive = false,
        public ?bool $isUndoable = null,
    ) {}

    /** @param string $expiresAt In RFC 3339. */
    public function toSchema(string $expiresAt): Schema
    {
        return new Schema(
            expiresAt: $expiresAt,
            label: $this->label,
            records: $this->records,
            summary: $this->summary,
            changes: $this->changes ?: Absent::Property,
            count: $this->count > count($this->records) ? $this->count : Absent::Property,
            destructive: $this->isDestructive ?: Absent::Property,
            iconNodes: IconDrawings::in($this->changes, $this->input) ?? Absent::Property,
            input: $this->input ?: Absent::Property,
            undoable: $this->isUndoable ?? Absent::Property,
        );
    }
}
