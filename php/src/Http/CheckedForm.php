<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;

/**
 * The form whose values a request writes, and what its record holds.
 *
 * @internal
 */
final readonly class CheckedForm
{
    /** @var array<string, list<array<string, mixed>>> The values of every item that the record holds, by the place of the item's fields. */
    public array $items;

    /**
     * @param  Resource<*>  $resource
     * @param  list<Field>  $seen
     * @param  array<string, mixed>  $stored
     * @param  array<string, list<string>>  $files  Those that each field may keep, by its place.
     * @param  list<string>|null  $only  The paths to check, or null for each.
     * @param  BoundAction|null  $action  The one whose modal the fields are of.
     * @param  SentForm|null  $as  What a page sends, or null for the values of a program, a cell or an import.
     * @param  list<string>  $withheld  The fields that the page shows without the value that the record has.
     */
    public function __construct(
        public Resource $resource,
        public Operation $operation,
        array $seen,
        public array $stored,
        public array $files,
        public ?Model $record = null,
        public ?array $only = null,
        public ?BoundAction $action = null,
        public ?SentForm $as = null,
        public array $withheld = [],
    ) {
        $this->items = self::itemsOf($seen, $stored);
    }

    /**
     * Whether a path names the field or something in it.
     */
    public function reads(string $path): bool
    {
        return self::covers($this->only, $path) || array_any($this->only ?? [], fn (string $one): bool => str_starts_with($one, "{$path}."));
    }

    /**
     * Whether the path is one of those, or under one.
     *
     * @param  list<string>|null  $only
     */
    public static function covers(?array $only, string $path): bool
    {
        return $only === null || array_any($only, fn (string $one): bool => $path === $one || str_starts_with($path, "{$one}."));
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array<string, list<array<string, mixed>>>
     */
    private static function itemsOf(array $fields, array $values, string $place = ''): array
    {
        $found = [];
        foreach ($fields as $field) {
            if (! $field instanceof ListField) {
                continue;
            }
            foreach ($field->itemsIn($values[$field->name()] ?? null) as $item) {
                $form = $field->itemForm($item);
                if ($form === null || ! is_array($item)) {
                    continue;
                }
                $inner = $form->schemaPath($place.$field->name());
                $own = $form->around($values) + $form->values($item);
                $found[$inner][] = $own;
                foreach (self::itemsOf($form->fields, $own, $inner) as $under => $levels) {
                    $found[$under] = [...$found[$under] ?? [], ...$levels];
                }
            }
        }

        return $found;
    }
}
