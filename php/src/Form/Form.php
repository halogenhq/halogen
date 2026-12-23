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
        if ($grant !== null) {
            foreach ($fields as $field) {
                if ($field instanceof OpensRecords) {
                    $field->grant($grant);
                }
            }
        }
        $seen = array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
        $components = [];
        foreach ($this->components as $component) {
            // What the policy leaves the user is set on the fields that they see.
            $shown = array_values(array_intersect_key($seen, array_flip(array_map(fn (Field $field): string => $field->name(), self::fieldsOf($component)))));
            if ($shown !== []) {
                $components[] = $component instanceof FormComponent ? $component->toSchema($shown) : $shown[0]->toSchema();
            }
        }

        return new Schema(
            columns: $this->columns ?? new Map($fields === [] ? [] : ['default' => 1, 'md' => 2]),
            components: $components,
        );
    }

    /** @return non-empty-list<Field> */
    private static function fieldsOf(Field|FormComponent $component): array
    {
        return $component instanceof Field ? [$component] : $component->fields();
    }
}
