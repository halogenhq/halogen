<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenRecord extends WireObject implements ScreenPart
{
    protected const array TAGS = ['type' => 'record'];

    public function __construct(
        public int|string $key,
        public string $resource,
        public string|Absent $heading = Absent::Property,
        public int|string|Absent $parent = Absent::Property,
        public ScreenPartWidth|Absent $width = Absent::Property,
    ) {}
}
