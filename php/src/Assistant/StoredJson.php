<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\Component;
use Halogen\Schema\ToolOutput;
use JsonSerializable;

/**
 * A part of a stored answer that goes back to the page as it was written.
 *
 * @internal
 */
final readonly class StoredJson implements Component, JsonSerializable, ToolOutput
{
    public function __construct(public object $value) {}

    public static function of(object $value): self
    {
        $json = json_decode(json_encode($value, JSON_THROW_ON_ERROR | JSON_PRESERVE_ZERO_FRACTION), flags: JSON_THROW_ON_ERROR);

        return new self(is_object($json) ? $json : (object) []);
    }

    /** @param array<string, mixed> $values A null takes the property away. */
    public function with(array $values): self
    {
        $entries = [...get_object_vars($this->value), ...$values];

        return new self((object) array_filter($entries, fn (mixed $value, string $name): bool => $value !== null || ! array_key_exists($name, $values), ARRAY_FILTER_USE_BOTH));
    }

    public function jsonSerialize(): object
    {
        return $this->value;
    }
}
