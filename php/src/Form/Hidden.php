<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Hidden as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Translation\PotentiallyTranslatedString;

/** A value that the form carries without showing it. A user can still change what their browser sends. */
final class Hidden extends Field
{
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

    public function toSchema(): Schema
    {
        return new Schema($this->base());
    }

    public function rules(): array
    {
        return match ($this->kind()) {
            ValueKind::Text => ['string'],
            ValueKind::Number => ['numeric'],
            ValueKind::Boolean => ['boolean:strict'],
            ValueKind::Date => ['date'],
            ValueKind::Json => ['array'],
            // A list in a plain column would fail in the database.
            null => [function (string $attribute, mixed $value, Closure $fail): void {
                /** @var Closure(string): PotentiallyTranslatedString $fail */
                if (! is_scalar($value)) {
                    $fail('validation.string')->translate();
                }
            }],
        };
    }
}
