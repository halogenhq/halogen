<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\TakesUploads;
use Halogen\RelatedValues\FileRules;
use Halogen\RelatedValues\RelatedValue;
use Halogen\Schema\Absent;
use Halogen\Schema\CustomField as Schema;
use Halogen\Schema\Map;
use Halogen\Support\DrawnByHost;
use Illuminate\Database\Eloquent\Model;

/** Takes a value in a component of the host's own, which its asset module registers under the component's name. */
final class CustomField extends Field implements DrawnByHost, TakesUploads
{
    use ChecksKind;

    /** @internal */
    public private(set) string $component = '';

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $props = [];

    private ?FileRules $fileRules = null;

    /**
     * The value is of the column's cast. One that a cast of the host's own reads takes `rules()` too.
     *
     * @param  Column<Model|Input, mixed>  $column
     */
    public static function make(Column $column, string $component): self
    {
        $field = new self($column);
        $field->component = $component;

        return $field;
    }

    /**
     * Takes a value that a class of your own reads and writes, since no column of the record holds it. `input()` names it.
     *
     * @template TModel of Model
     *
     * @param  Column<TModel, mixed>  $column
     * @param  RelatedValue<TModel, *>  $value
     */
    public static function related(Column $column, RelatedValue $value, string $component): self
    {
        return self::make($column, $component)->keptBy($value);
    }

    /** What the create page starts with. */
    public function default(mixed $value): self
    {
        return $this->setDefault($value);
    }

    /** @param array<string, mixed> $props What the component takes beside the value, for any user to read. */
    public function props(array $props): self
    {
        $this->props = $props;

        return $this;
    }

    /** Lets the component upload files, which the related value takes as the record saves. */
    public function uploads(FileRules $rules): self
    {
        $this->fileRules = $rules;

        return $this;
    }

    public function accepts(): array
    {
        return ValueKind::cases();
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), $this->component, new Map($this->props), $this->fileRules?->toSchema() ?? Absent::Property);
    }

    /** @internal */
    public function blank(): mixed
    {
        return $this->related !== null && $this->takesArray() ? [] : null;
    }

    public function takesFiles(): bool
    {
        return $this->fileRules !== null;
    }

    public function fileRules(): array
    {
        return $this->fileRules?->rules() ?? [];
    }

    /** @internal */
    public function problems(): array
    {
        return [
            ...($this->fileRules !== null && $this->related === null ? ['uploads files, which only `CustomField::related()` has a class to take.'] : []),
            ...$this->fileRules?->problems() ?? [],
        ];
    }

    protected function isScalar(mixed $value): bool
    {
        return is_scalar($value) || is_array($value) && $this->takesArray();
    }
}
