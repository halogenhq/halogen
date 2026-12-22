<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class DeriveTemplate extends WireObject
{
    public function __construct(public string $template) {}
}
