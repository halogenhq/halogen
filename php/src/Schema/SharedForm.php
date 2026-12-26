<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedForm extends WireObject implements SharedContext
{
    protected const array TAGS = ['type' => 'form'];

    /** @param  Map<mixed>  $values */
    public function __construct(
        public string $resource,
        public Map $values,
        public int|string|Absent $key = Absent::Property,
        public int|string|Absent $parent = Absent::Property,
    ) {}
}
