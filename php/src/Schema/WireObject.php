<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

/** @internal */
abstract readonly class WireObject implements JsonSerializable
{
    // What every value of the type writes beside its properties.
    protected const array TAGS = [];

    // The properties whose own properties the wire holds in their place.
    protected const array SPREADS = [];

    // An object with every property absent must still be `{}`, where PHP would write `[]`.
    public function jsonSerialize(): object
    {
        $wire = static::TAGS;
        foreach (get_object_vars($this) as $name => $value) {
            if (in_array($name, static::SPREADS, true) && ($value instanceof self || $value instanceof Map)) {
                $wire += (array) $value->jsonSerialize();
            } elseif ($value !== Absent::Property) {
                $wire[$name] = $value;
            }
        }

        return (object) $wire;
    }
}
