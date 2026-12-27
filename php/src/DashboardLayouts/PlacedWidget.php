<?php

declare(strict_types=1);

namespace Halogen\DashboardLayouts;

use JsonSerializable;

/**
 * A widget as a layout keeps it, with the width that the user chose.
 *
 * @internal
 */
final readonly class PlacedWidget implements JsonSerializable
{
    /** @param int|'full'|null $columnSpan */
    public function __construct(public string $name, public int|string|null $columnSpan = null, public bool $isHidden = false) {}

    /** What the database holds, or null for what a layout can't. */
    public static function read(mixed $stored): ?self
    {
        $name = is_array($stored) ? $stored['name'] ?? null : null;

        return is_array($stored) && is_string($name) ? new self($name, self::width($stored['columnSpan'] ?? null), ($stored['hidden'] ?? false) === true) : null;
    }

    /** @return int|'full'|null */
    public static function width(mixed $width): int|string|null
    {
        return $width === 'full' || is_int($width) && $width >= 1 && $width <= 255 ? $width : null;
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return ['name' => $this->name, ...($this->columnSpan === null ? [] : ['columnSpan' => $this->columnSpan]), ...($this->isHidden ? ['hidden' => true] : [])];
    }
}
