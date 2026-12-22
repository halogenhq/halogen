<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;

final class TextInput extends Field
{
    /** @param Column<Model, string|int|float> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number];
    }
}
