<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

final readonly class CustomIcon implements JsonSerializable
{
    public function __construct(public string $name) {}

    public function jsonSerialize(): string
    {
        return "custom:{$this->name}";
    }
}
