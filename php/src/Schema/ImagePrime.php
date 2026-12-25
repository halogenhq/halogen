<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ImagePrime extends WireObject implements BuiltinComponent
{
    protected const array TAGS = ['component' => 'Image'];

    protected const array SPREADS = ['visibility'];

    /**
     * @param  Map<int>|Absent  $columnOrder
     * @param  Map<'full'|int>|Absent  $columnSpan
     * @param  Map<int>|Absent  $columnStart
     */
    public function __construct(
        public string $url,
        public Visibility $visibility = new Visibility,
        public string|Absent $alt = Absent::Property,
        public Map|Absent $columnOrder = Absent::Property,
        public Map|Absent $columnSpan = Absent::Property,
        public Map|Absent $columnStart = Absent::Property,
        public int|Absent $imageHeight = Absent::Property,
        public int|Absent $imageWidth = Absent::Property,
    ) {}
}
