<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

abstract readonly class WireObject implements JsonSerializable
{
    // An object with every property absent must still be `{}`, where PHP would write `[]`.
    public function jsonSerialize(): object
    {
        return (object) array_filter(get_object_vars($this), fn (mixed $value): bool => $value !== Absent::Property);
    }
}
