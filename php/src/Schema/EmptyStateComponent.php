<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class EmptyStateComponent extends WireObject
{
    public function __construct(
        public string $component,
        public mixed $props,
    ) {}
}
