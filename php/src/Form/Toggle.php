<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Toggle as Schema;
use Illuminate\Database\Eloquent\Model;

final class Toggle extends Field
{
    /** @param Column<Model, bool> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Boolean];
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base());
    }

    public function rules(): array
    {
        return ['boolean:strict'];
    }

    public function defaults(): array
    {
        return [$this->name() => false];
    }
}
