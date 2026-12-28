<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\OneTimeCodeInput as Schema;
use Illuminate\Database\Eloquent\Model;

/** Takes a code of digits, one box for each. */
final class OneTimeCodeInput extends Field
{
    use TakesNull;

    private int $length = 6;

    private bool $submitsOnCompletion = false;

    /** @param Column<Model|Input, string> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    public function length(int $digits): self
    {
        $this->length = $digits;

        return $this;
    }

    public function submitOnCompletion(): self
    {
        $this->submitsOnCompletion = true;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            length: $this->length,
            nullable: $this->isNullable ?: Absent::Property,
            submitOnCompletion: $this->submitsOnCompletion ?: Absent::Property,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', "digits:{$this->length}"];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }

    /** @internal */
    public function problems(): array
    {
        return $this->length < 1 || $this->length > 255 ? ["has {$this->length} digits: take from 1 to 255."] : [];
    }
}
