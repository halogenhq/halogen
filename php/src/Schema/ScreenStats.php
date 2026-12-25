<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenStats extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'stats'];

    /** @param  list<ScreenStat>  $stats */
    public function __construct(
        public array $stats,
        public string|Absent $heading = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
