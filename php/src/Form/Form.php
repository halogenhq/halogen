<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Form as Schema;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;

final class Form
{
    /** @var Map<int>|null */
    private ?Map $columns = null;

    /** @param list<Field> $fields */
    private function __construct(public readonly array $fields) {}

    /** @param list<Field> $fields */
    public static function make(array $fields): self
    {
        return new self($fields);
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
     */
    public function toSchema(array $fields): Schema
    {
        return new Schema(
            columns: $this->columns ?? new Map($fields === [] ? [] : ['default' => 1, 'md' => 2]),
            components: array_map(fn (Field $field) => $field->toSchema(), $fields),
        );
    }
}
