<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

/** @internal */
final readonly class FilterValue implements JsonSerializable
{
    /** @param string|list<string>|Map<FilterValue> $value */
    public function __construct(public string|array|Map $value) {}

    /** @return string|list<string>|Map<FilterValue> */
    public function jsonSerialize(): string|array|Map
    {
        return $this->value;
    }
}
