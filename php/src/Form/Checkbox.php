<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Schema\Absent;
use Halogen\Schema\Checkbox as Schema;
use Illuminate\Database\Eloquent\Model;

final class Checkbox extends Field
{
    use TakesBoolean;

    /** @param Column<Model|Input, bool> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), accepted: $this->isAccepted ? true : Absent::Property);
    }
}
