<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class SharedScreen extends WireObject implements SharedContext
{
    protected const array TAGS = ['type' => 'screen'];

    public function __construct(public string $id) {}
}
