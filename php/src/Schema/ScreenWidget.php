<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenWidget extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'widget'];

    /** @param  Map<mixed>|Absent  $filters */
    public function __construct(
        public string $widget,
        public Map|Absent $filters = Absent::Property,
        public string|Absent $heading = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
