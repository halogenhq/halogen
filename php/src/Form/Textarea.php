<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\Textarea as Schema;
use Illuminate\Database\Eloquent\Model;

final class Textarea extends Field
{
    use TakesText;

    private ?int $rows = null;

    private bool $hasAutosize = false;

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** What the create page starts with. */
    public function default(string $text): self
    {
        return $this->setDefault($text);
    }

    public function rows(int $rows): self
    {
        $this->rows = $rows;

        return $this;
    }

    /** Grows the input with its text. */
    public function autosize(): self
    {
        $this->hasAutosize = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            autosize: $this->hasAutosize ? true : Absent::Property,
            maxLength: $this->maxLength ?? Absent::Property,
            nullable: $this->isNullable ? true : Absent::Property,
            rows: $this->rows ?? Absent::Property,
        );
    }

    public function rules(): array
    {
        return ['string', ...($this->maxLength === null ? [] : ["max:{$this->maxLength}"])];
    }

    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }
}
