<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use DateTimeInterface;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;

final class TextColumn extends Column
{
    /** @param ModelColumn<Model, string|int|float|BackedEnum|DateTimeInterface> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** @param RelatedColumn<*, string|int|float|BackedEnum|DateTimeInterface> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number, ValueKind::Date];
    }
}
