<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\RelatedItems;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;

/**
 * The private files of a list's items in what a program sends. A read may give one as null, so a null that comes back never
 * removes one, and an empty list does.
 *
 * @internal
 */
final readonly class ItemFiles
{
    public function __construct(private RelatedItems $items) {}

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $sent
     * @param  bool  $isAddressed  Whether the program reads a file by its address.
     * @return array<string, mixed> With the file that each related record holds in place of its null.
     *
     * @throws ValidationException
     */
    public function received(?Model $record, array $fields, array $sent, bool $isAddressed = false): array
    {
        $refused = [];
        if ($record?->exists === true) {
            $sent = $this->kept($record, $fields, $sent, '', $refused);
        }
        if ($refused !== []) {
            throw ValidationException::withMessages(array_fill_keys($refused, $isAddressed
                ? 'A `null` doesn\'t tell whether the item keeps its file. Send the address that a read gives of the file to keep it, or `[]` for an item without one.'
                : 'A read gives a private file as `null`, so this write can\'t tell whether the item keeps its file. Send `[]` for an item without one, or change the list in the panel.'));
        }

        return FormTree::map($fields, $sent, fn (FieldAt $at): array => $at->field instanceof FileUpload && $at->value === [] ? [$at->field->name() => $at->field->blank()] : []);
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $sent
     * @param  list<string>  $refused  Takes the place of each file that no key ties to an item.
     * @return array<string, mixed>
     */
    private function kept(Model $record, array $fields, array $sent, string $path, array &$refused): array
    {
        foreach ($fields as $field) {
            $name = $field->name();
            if (! array_key_exists($name, $sent) || ! array_any(iterator_to_array(FormTree::declared([$field]), false), self::isPrivate(...))) {
                continue;
            }
            $value = $sent[$name];
            if ($field instanceof RelatedRecord) {
                $row = is_array($value) ? $this->items->one($record, $field) : null;
                if ($row !== null) {
                    /** @var array<string, mixed> $value */
                    $sent[$name] = $this->kept($row, $field->itemForms()[0]->fields, $value, "{$path}{$name}.", $refused);
                }
            } elseif ($field instanceof Repeater && ! $field->isJson()) {
                $sent[$name] = is_array($value) ? $this->ofRows($record, $field, $value, "{$path}{$name}", $refused) : $value;
            } elseif ($field instanceof ListField) {
                array_push($refused, ...self::untold($field, $record->getAttribute($name), $value, $path));
            } elseif ($field instanceof FileUpload && $value === null) {
                $held = FileUpload::paths($record->getAttribute($name));
                $sent[$name] = $field->isList() ? $held : $held[0] ?? null;
            }
        }

        return $sent;
    }

    /**
     * @param  Repeater<*>  $list
     * @param  array<array-key, mixed>  $items
     * @param  list<string>  $refused
     * @return array<array-key, mixed>
     */
    private function ofRows(Model $record, Repeater $list, array $items, string $path, array &$refused): array
    {
        $key = (string) $list->keyName();
        $rows = [];
        foreach ($this->items->rows($record, $list) as $row) {
            $rows[RelatedItems::text($row->getAttribute($key))] = $row;
        }
        foreach ($items as $index => $item) {
            $row = is_array($item) ? $rows[RelatedItems::text($item[$key] ?? null)] ?? null : null;
            if ($row !== null) {
                /** @var array<string, mixed> $item */
                $items[$index] = $this->kept($row, $list->itemForms()[0]->fields, $item, "{$path}.{$index}.", $refused);
            }
        }

        return $items;
    }

    /**
     * The items of a column have no key, so nothing says which of them held a file that the list would lose.
     *
     * @return list<string> Where the files are that were sent as null or not at all.
     */
    private static function untold(ListField $list, mixed $stored, mixed $sent, string $path): array
    {
        $held = $blank = [];
        foreach (FormTree::values([$list], [$list->name() => $stored instanceof Arrayable ? $stored->toArray() : $stored]) as $at) {
            if (self::isPrivate($at->field)) {
                $held[$at->place] = [...$held[$at->place] ?? [], ...FileUpload::paths($at->value)];
            }
        }
        foreach ($held === [] ? [] : FormTree::values([$list], [$list->name() => $sent], path: $path) as $at) {
            if (! self::isPrivate($at->field)) {
                continue;
            }
            $held[$at->place] = array_diff($held[$at->place] ?? [], FileUpload::paths($at->value));
            if ($at->value === null) {
                $blank[$at->place][] = $at->path;
            }
        }

        return array_merge([], ...array_values(array_intersect_key($blank, array_filter($held))));
    }

    private static function isPrivate(Field $field): bool
    {
        return $field instanceof FileUpload && ! $field->storage()->isPublic();
    }
}
