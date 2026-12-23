<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Form as Schema;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Support\Responsive;

final class Form
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    /** @var list<Field> */
    public readonly array $fields;

    /** @param list<Field|FormComponent> $components */
    private function __construct(private readonly array $components)
    {
        $this->fields = array_merge([], ...array_map(self::fieldsOf(...), $components));
    }

    /** @param list<Field|FormComponent> $components */
    public static function make(array $components): self
    {
        return new self($components);
    }

    /** @param array<string, int> $columns How many columns by the container's size, as in `['default' => 1, 'md' => 2, 'xl' => 3]`. */
    public function columns(array $columns): self
    {
        $this->columns = Responsive::counts($columns);

        return $this;
    }

    /**
     * @internal
     *
     * @param  list<Field>  $fields  Those of the form that the user sees.
     * @param  (Closure(Field, OfferedRecords): OptionModals)|null  $grant  What the user may open beside each choice of related records.
     */
    public function toSchema(array $fields, ?Closure $grant = null): Schema
    {
        $names = array_map(fn (Field $field): string => $field->name(), $fields);
        $seen = array_filter($this->components, fn (Field|FormComponent $component): bool => in_array(self::fieldsOf($component)[0]->name(), $names, true));
        foreach ($seen as $component) {
            if ($grant !== null && $component instanceof OpensRecords) {
                $component->grant($grant);
            }
        }

        return new Schema(
            columns: $this->columns ?? new Map($fields === [] ? [] : ['default' => 1, 'md' => 2]),
            components: array_map(fn (Field|FormComponent $component) => $component->toSchema(), array_values($seen)),
        );
    }

    /** @return non-empty-list<Field> */
    private static function fieldsOf(Field|FormComponent $component): array
    {
        return $component instanceof Field ? [$component] : $component->fields();
    }
}
