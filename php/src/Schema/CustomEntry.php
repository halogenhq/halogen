<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CustomEntry extends WireObject implements Component
{
    protected const array TAGS = ['custom' => 'entry'];

    protected const array SPREADS = ['entryBase'];

    public function __construct(
        public EntryBase $entryBase,
        public string $component,
        public mixed $props,
    ) {}
}
