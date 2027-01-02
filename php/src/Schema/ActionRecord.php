<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ActionRecord extends WireObject
{
    public function __construct(public string $resource, public string $key, public string $title, public string $modelLabel) {}
}
