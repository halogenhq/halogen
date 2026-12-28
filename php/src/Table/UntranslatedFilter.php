<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Translations;
use Halogen\Schema\Map;
use Halogen\Schema\SelectFilter as Schema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records whose translated column has no value in the language that the user picks. */
final class UntranslatedFilter extends ValueFilter
{
    /** @param ModelColumn<Model, mixed> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    public function accepts(): array
    {
        return [ValueKind::Json];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), options: new Map(Translations::current()->names));
    }

    /** @internal */
    public function read(string|array $asked): ?string
    {
        return is_string($asked) && isset(Translations::current()->names[$asked]) ? $asked : null;
    }

    /** @internal */
    public function initial(): null
    {
        return null;
    }

    /** @internal */
    public function apply(Builder $query, string|array $value): void
    {
        if ($this->column === null || ! is_string($value) || ! isset(Translations::current()->names[$value])) {
            return;
        }
        $path = $query->qualifyColumn($this->column->name())."->{$value}";
        $query->where(fn (Builder $query) => $query->whereNull($path)->orWhere($path, ''));
    }
}
