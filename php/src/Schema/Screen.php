<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Screen extends WireObject
{
    /** @param  list<ScreenPart>  $parts */
    public function __construct(
        public array $parts,
        public string $title,
        public string|Absent $description = Absent::Property,
    ) {}
}
