<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Generator;
use Halogen\Schema\Operation;

/**
 * The fields of a form with those of the items that its lists hold.
 *
 * @internal
 */
final class FormTree
{
    /**
     * Each field with its value, a list before what its items hold.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @param  bool  $isWhole  Reads the fields of an item that the user doesn't see too.
     * @param  ?Operation  $shownOn  Leaves out the fields that the operation's page doesn't show.
     * @return Generator<int, FieldAt>
     */
    public static function values(array $fields, array $values, bool $isWhole = false, string $path = '', string $place = '', ?Operation $shownOn = null): Generator
    {
        foreach ($fields as $field) {
            if ($shownOn !== null && ! $field->showsOn($shownOn)) {
                continue;
            }
            $name = $field->name();
            $value = $values[$name] ?? null;
            yield new FieldAt($field, $value, $path.$name, $place.$name, $values);
            if (! $field instanceof ListField) {
                continue;
            }
            foreach ($field->itemsIn($value) as $index => $item) {
                $form = $field->itemForm($item);
                if ($form !== null && is_array($item)) {
                    foreach (self::values($isWhole ? $form->form->fields : $form->fields, $form->values($item), $isWhole, $form->path($path.$name, $index), $form->schemaPath($place.$name), $shownOn) as $one) {
                        yield $one;
                    }
                }
            }
        }
    }

    /**
     * Each field of an item that the user adds to one of the lists, with what it starts with.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return Generator<int, FieldAt>
     */
    public static function added(array $fields, array $values, Operation $operation, string $place = ''): Generator
    {
        foreach ($fields as $list) {
            if (! $list instanceof ListField || ! $list->showsOn($operation)) {
                continue;
            }
            $value = $values[$list->name()] ?? null;
            foreach ($list->itemForms() as $form) {
                $inner = $form->schemaPath($place.$list->name());
                // The one record of a layout that is there already starts nothing but the items of its own lists.
                $held = $form->isOne && is_array($value) ? $form->values($value) : null;
                $start = $held ?? self::starts($form->fields, $operation);
                foreach ($held === null ? $form->fields : [] as $field) {
                    if ($field->showsOn($operation)) {
                        $at = $inner.$field->name();
                        yield new FieldAt($field, $start[$field->name()] ?? null, $at, $at, $start);
                    }
                }
                foreach (self::added($form->fields, $start, $operation, $inner) as $one) {
                    yield $one;
                }
            }
        }
    }

    /**
     * What the fields that the operation's page shows start with.
     *
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public static function starts(array $fields, Operation $operation): array
    {
        return array_merge([], ...array_map(fn (Field $field): array => $field->showsOn($operation) ? $field->defaults() : [], $fields));
    }

    /**
     * Changes the value of each field that is no list.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @param  Closure(FieldAt): array<string, mixed>  $change  Gives the values to put in place, by field.
     * @return array<string, mixed>
     */
    public static function map(array $fields, array $values, Closure $change, string $path = '', string $place = ''): array
    {
        foreach ($fields as $field) {
            $name = $field->name();
            if (! array_key_exists($name, $values)) {
                continue;
            }
            if (! $field instanceof ListField) {
                $values = [...$values, ...$change(new FieldAt($field, $values[$name], $path.$name, $place.$name, $values))];
            } elseif (is_array($values[$name])) {
                $values[$name] = $field->map(
                    $values[$name],
                    fn (array $item, ItemForm $form, int|string $index): array => self::map($form->form->fields, $item, $change, $form->path($path.$name, $index), $form->schemaPath($place.$name)),
                    keepsOthers: true,
                );
            }
        }

        return $values;
    }

    /**
     * Each field that the form declares, by its place.
     *
     * @param  list<Field>  $fields
     * @return Generator<string, Field>
     */
    public static function declared(array $fields, string $place = ''): Generator
    {
        foreach ($fields as $field) {
            yield $place.$field->name() => $field;
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $form) {
                yield from self::declared($form->form->fields, $form->schemaPath($place.$field->name()));
            }
        }
    }

    /**
     * The field at a place after the lists that hold it, or nothing where the user sees none.
     *
     * @param  list<Field>  $fields
     * @param  Operation|null  $writtenOn  Leaves out the fields that this operation doesn't write.
     * @param  Operation|null  $shownOn  Leaves out the fields that this operation's page doesn't show.
     * @param  (Closure(Field): bool)|null  $answers  Whether a field at the place is the one asked for.
     * @return list<Field>
     */
    public static function chain(array $fields, string $place, ?Operation $writtenOn = null, ?Operation $shownOn = null, ?Closure $answers = null): array
    {
        foreach ($fields as $field) {
            if ($writtenOn !== null && ! $field->writesOn($writtenOn) || $shownOn !== null && ! $field->showsOn($shownOn)) {
                continue;
            }
            $name = $field->name();
            if ($name === $place && ($answers === null || $answers($field))) {
                return [$field];
            }
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $form) {
                $prefix = $form->schemaPath($name);
                $inner = str_starts_with($place, $prefix) ? self::chain($form->fields, substr($place, strlen($prefix)), $writtenOn, $shownOn, $answers) : [];
                if ($inner !== []) {
                    return [$field, ...$inner];
                }
            }
        }

        return [];
    }
}
