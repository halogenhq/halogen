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

    private ?int $cols = null;

    private bool $hasAutosize = false;

    private bool $allowsGrammarly = true;

    /** @param Column<Model|Input, string|array<string, string>> $column A list of texts by language is for translatable() alone. */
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

    /** The width in characters. */
    public function cols(int $cols): self
    {
        $this->cols = $cols;

        return $this;
    }

    public function withoutGrammarly(): self
    {
        $this->allowsGrammarly = false;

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
        return $this->isTranslatable ? [ValueKind::Json] : [ValueKind::Text];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            autosize: $this->hasAutosize ? true : Absent::Property,
            cols: $this->cols ?? Absent::Property,
            maxLength: $this->maxLength ?? Absent::Property,
            minLength: $this->minLength ?? Absent::Property,
            nullable: $this->isNullable ? true : Absent::Property,
            rows: $this->rows ?? Absent::Property,
            withoutGrammarly: $this->allowsGrammarly ? Absent::Property : true,
        );
    }

    /** @internal */
    public function validationRules(): array
    {
        return ['string', ...$this->lengthRules(isNumber: false)];
    }

    /** @internal */
    public function blank(): ?string
    {
        return $this->isNullable ? null : '';
    }

    /** @internal */
    public function problems(): array
    {
        return [...$this->patternProblems(), ...$this->translationProblems()];
    }

    protected function isScalar(mixed $value): bool
    {
        return is_string($value);
    }
}
