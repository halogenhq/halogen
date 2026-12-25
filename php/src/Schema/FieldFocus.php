<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class FieldFocus extends WireObject
{
    public function __construct(public ?string $path) {}
}
