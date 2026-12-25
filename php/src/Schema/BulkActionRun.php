<?php

declare(strict_types=1);

namespace Halogen\Schema;

// Either `keys` or `all` says which records it runs on.
/** @internal */
final readonly class BulkActionRun extends WireObject
{
    /**
     * @param  Map<mixed>  $input
     * @param  list<string>|Absent  $keys
     * @param  Map<int|string>|Absent  $versions
     * @param  list<string>|Absent  $except
     */
    public function __construct(
        public Map $input,
        public array|Absent $keys = Absent::Property,
        public Map|Absent $versions = Absent::Property,
        public true|Absent $all = Absent::Property,
        public array|Absent $except = Absent::Property,
    ) {}
}
