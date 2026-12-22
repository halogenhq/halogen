<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ColumnLayoutColumn extends WireObject implements ColumnLayout
{
    protected const array TAGS = ['type' => 'column'];

    public function __construct(public string $name) {}
}
