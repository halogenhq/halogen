<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\BuiltinComponent;

/**
 * What the user sees of a form.
 *
 * @internal
 */
final readonly class ShownForm
{
    /** @var array<string, Field> */
    private array $fields;

    /**
     * @param  list<Field>  $fields
     * @param  Closure(string): bool  $allows  Whether the policy's method lets the user see what asks for it.
     */
    public function __construct(array $fields, private Closure $allows)
    {
        $this->fields = array_combine(array_map(fn (Field $field): string => $field->name(), $fields), $fields);
    }

    /** The field with what the policy leaves the user, or null for one that they don't see. */
    public function field(Field $field): ?Field
    {
        return $this->fields[$field->name()] ?? null;
    }

    /** @return list<Field> */
    public function fields(): array
    {
        return array_values($this->fields);
    }

    public function shows(Shown $shown): bool
    {
        return array_all($shown->abilities, $this->allows);
    }

    /**
     * @param  list<Field|FormComponent>  $components
     * @return list<BuiltinComponent>
     */
    public function draw(array $components): array
    {
        return array_values(array_filter(array_map(
            fn (Field|FormComponent $component): ?BuiltinComponent => $component instanceof Field ? $this->field($component)?->toSchema() : $component->toSchema($this),
            $components,
        )));
    }
}
