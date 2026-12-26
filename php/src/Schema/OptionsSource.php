<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OptionsSource extends WireObject
{
    /**
     * @param  list<string>  $codes
     * @param  list<string>|Absent  $preferred
     */
    public function __construct(
        public array $codes,
        public CodeKind $kind,
        public array|Absent $preferred = Absent::Property,
    ) {}
}
