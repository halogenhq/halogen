<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\CheckboxColumn as Schema;
use Illuminate\Database\Eloquent\Model;

/** A checkbox in each row. */
final class CheckboxColumn extends EditableColumn
{
    /** @param ModelColumn<Model, bool> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Boolean];
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), withoutOptimistic: $this->shownWithoutOptimistic());
    }
}
