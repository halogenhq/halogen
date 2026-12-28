<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Hidden as Schema;
use Illuminate\Database\Eloquent\Model;

/** A value that the form carries without showing it. A user can still change what their browser sends. */
final class Hidden extends Field
{
    use ChecksKind;

    /** @param Column<Model|Input, mixed> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(mixed $value): self
    {
        return $this->setDefault($value);
    }

    public function accepts(): array
    {
        return ValueKind::cases();
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base());
    }
}
