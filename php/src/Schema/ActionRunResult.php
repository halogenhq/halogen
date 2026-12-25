<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActionRunResult extends WireObject
{
    /** @param  list<RecordOutcome>  $records */
    public function __construct(
        public mixed $data,
        public array $records,
    ) {}
}
