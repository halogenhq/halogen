<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Schema\NumberFormat;
use Halogen\Schema\Stat;
use JsonSerializable;

/**
 * A value that a part shows, as the model reads it.
 *
 * @internal
 */
final readonly class ShownFigure implements JsonSerializable
{
    public function __construct(public string $label, public int|float|string|null $value, public ?NumberFormat $format = null) {}

    public static function ofStat(Stat $stat): self
    {
        return new self($stat->label, $stat->value, $stat->numeric instanceof NumberFormat ? $stat->numeric : null);
    }

    /** @return array<string, mixed> */
    public function jsonSerialize(): array
    {
        return ['label' => $this->label, 'value' => $this->value, ...($this->format === null ? [] : ['format' => $this->format])];
    }
}
