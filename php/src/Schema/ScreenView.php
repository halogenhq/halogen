<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenView extends WireObject
{
    /** @param  list<ScreenPartView>  $parts */
    public function __construct(
        public array $parts,
        public string $title,
        public string|Absent $description = Absent::Property,
        public string|Absent $url = Absent::Property,
    ) {}
}
