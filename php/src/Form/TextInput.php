<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\TextInput as Schema;
use Halogen\Schema\TextInputType;
use Illuminate\Database\Eloquent\Model;

final class TextInput extends Field
{
    private ?int $maxLength = null;

    /** @param Column<Model, string|int|float> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function maxLength(int $length): self
    {
        $this->maxLength = $length;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Number];
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            maxLength: $this->maxLength ?? Absent::Property,
            type: $this->kind() === ValueKind::Number ? TextInputType::Number : Absent::Property,
        );
    }

    public function rules(): array
    {
        return [
            $this->kind() === ValueKind::Number ? 'numeric' : 'string',
            ...($this->maxLength === null ? [] : ["max:{$this->maxLength}"]),
        ];
    }
}
