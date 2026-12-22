<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Illuminate\Database\Eloquent\Model;

final class IconColumn extends Column
{
    /** @param ModelColumn<Model, bool> $column */
    public static function boolean(ModelColumn $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Boolean];
    }
}
