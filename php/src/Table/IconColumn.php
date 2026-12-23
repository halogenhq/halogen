<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\IconColumn as Schema;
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

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), boolean: true);
    }
}
