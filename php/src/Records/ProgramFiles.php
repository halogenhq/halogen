<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Ai\ProgramOperation;
use Halogen\Api\ApiRoutes;
use Halogen\Eloquent\Column;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Files\FileSaves;
use Halogen\Files\FileStorage;
use Halogen\Files\HeldFile;
use Halogen\Files\RecordFiles;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\ItemForm;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Http\ListTables;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryStates;
use Halogen\Schema\FileDetails;
use Halogen\Table\Column as TableColumn;
use Halogen\Table\Computed;
use Halogen\Table\ImageColumn;
use Halogen\Table\Lens;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;

/**
 * The files that the API gives of a record, each by its place as validation writes it: `cover`, `slides.0` or
 * `speakers.0.headshot`.
 *
 * @internal
 */
final readonly class ProgramFiles
{
    public function __construct(
        private ProgramGate $gate,
        private ResourceAccess $access,
        private RecordEntries $entries,
        private RecordValues $values,
        private RecordFiles $files,
        private RecordForm $form,
        private RelatedItems $items,
        private ListTables $tables,
    ) {}

    /**
     * The places of the files, with `*` for the position in a list of items, as in `speakers.*.headshot`. A host's own
     * representation has none, since its class says all that a program reads.
     *
     * @return list<string>
     */
    public static function places(Exposed $at): array
    {
        if (! $at->access->opens(ProgramOperation::View) || $at->representation() !== null) {
            return [];
        }
        $infolist = $at->resource->resolveInfolist();
        $places = $infolist === null
            ? self::ofFields($at->resource->resolveForm()->fields)
            : self::ofEntries(array_values(array_filter($infolist->entries, $at->tellsEntry(...))));
        foreach (self::lists($at, $at->resource->resolveLenses()) as $list) {
            array_push($places, ...array_map(fn (ImageColumn $column): string => $column->name(), self::images($list->resolveTable()->columns)));
        }
        $places = array_filter($places, fn (string $place): bool => ! in_array(explode('.', $place)[0], $at->access->withheld, true));
        sort($places);

        return array_values(array_unique($places));
    }

    /**
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function ofFields(array $fields, string $under = ''): array
    {
        $places = [];
        foreach ($fields as $field) {
            $place = $under.$field->name();
            if ($field instanceof FileUpload) {
                $places[] = $place;
            }
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $form) {
                array_push($places, ...self::ofFields($form->form->fields, $place.($field instanceof RelatedRecord ? '.' : '.*.')));
            }
        }

        return $places;
    }

    /**
     * @param  list<Entry>  $entries
     * @return list<string>
     */
    private static function ofEntries(array $entries, string $under = ''): array
    {
        $places = [];
        foreach ($entries as $entry) {
            $place = $under.$entry->name();
            if (self::storage($entry) !== null) {
                $places[] = $place;
            } elseif ($entry instanceof RepeatableEntry) {
                array_push($places, ...self::ofEntries($entry->entries(), "{$place}.*."));
            }
        }

        return $places;
    }

    /** The file at the place, or null where the program reads none: the field is unknown, hidden or empty. */
    public function file(Exposed $at, Model $record, string $place): ?HeldFile
    {
        $this->gate->authorize($at, ProgramOperation::View, $record);
        if ($at->representation() !== null) {
            return null;
        }
        $found = null;
        $isDeclared = false;
        $this->visit($at, $record, function (FileStorage $storage, mixed $value, string $path, string $field, bool $isShown, Closure $names) use ($place, &$found, &$isDeclared): void {
            if ($place !== $path && ! str_starts_with($place, "{$path}.")) {
                return;
            }
            $isDeclared = true;
            $held = $isShown ? self::pathAt($value, substr($place, strlen($path) + 1)) : null;
            $found ??= $held === null ? null : new HeldFile($storage, $held, $names([$held])[$held] ?? null);
        });

        return $isDeclared ? $found : $this->listed($at, $record, $place);
    }

    /** The file of an image column of one of the lists. */
    private function listed(Exposed $at, Model $record, string $place): ?HeldFile
    {
        [$name, $rest] = [...explode('.', $place, 2), ''];
        foreach (self::lists($at, $this->access->lenses($at->resource)) as $list) {
            $column = array_find(self::images($this->tables->of($list)->columns), fn (ImageColumn $column): bool => $column->name() === $name);
            $storage = $column?->storage();
            if ($column === null || $storage === null || ! $this->access->shows($list, $column, $record)) {
                continue;
            }
            $path = self::pathAt($this->values->attributes($record, [$name])[$name] ?? null, $rest);
            if ($path !== null) {
                return new HeldFile($storage, $path, null);
            }
        }

        return null;
    }

    /**
     * What the API says of a form's values, with the address of each file in place of its path.
     *
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $values
     * @return array<string, mixed>
     */
    public function ofForm(Exposed $at, Model $record, array $fields, array $values): array
    {
        return $this->map($record, $fields, $values, fn (FieldAt $file, bool $isShown): mixed => $isShown && $file->field instanceof FileUpload
            ? self::addressed(self::addresses($at, $record, $file->field->storage(), $file->value, $file->path), $file->value)
            : null);
    }

    /**
     * What the API says of an entry's files, whose addresses take the place of the page's links.
     *
     * @param  Model|array<mixed>  $of  The record, or the item of a list that it shows.
     */
    public function ofEntry(Exposed $at, Model $record, Model|array $of, ImageEntry|FileEntry $entry, mixed $shown, string $path): mixed
    {
        $storage = $entry->storage();
        // What a policy keeps from the user has no state, or an empty one.
        if ($storage === null || $shown === null || $shown === []) {
            return $shown;
        }
        $value = $this->held($of, $entry);
        $addresses = self::addresses($at, $record, $storage, $value, $path);
        if ($entry instanceof ImageEntry) {
            return self::addressed($entry->checksFileExistence ? array_filter($addresses, fn (string $held): bool => $storage->disk()->fileExists($held)) : $addresses, $value);
        }
        if ($storage->isPublic() || ! is_array($shown)) {
            return $shown;
        }

        return array_map(fn (mixed $details, string $address): mixed => $details instanceof FileDetails && $details->downloadUrl !== Absent::Property
            ? new FileDetails($details->name, $address, size: $details->size, type: $details->type, url: $details->url === Absent::Property ? Absent::Property : $address, viewer: $details->viewer)
            : $details, $shown, array_keys($addresses));
    }

    /**
     * What the API says of a row, whose images are at the addresses that the record gives them.
     *
     * @param  list<TableColumn>  $columns
     * @param  array<string, mixed>  $row
     * @return array<string, mixed>
     */
    public function ofRow(Exposed $at, Model $record, array $columns, array $row): array
    {
        foreach (self::images($columns) as $column) {
            $name = $column->name();
            $storage = $column->storage();
            if ($storage !== null && isset($row[$name])) {
                $value = $this->values->attributes($record, [$name])[$name] ?? null;
                $row[$name] = self::addressed(self::addresses($at, $record, $storage, $value, $name), $value);
            }
        }

        return $row;
    }

    /**
     * What a program sent, with the path of each file that it named by the address that a read of the record gives it. It
     * compares whole texts within a field and reads no address, so any other text stays for the write to refuse.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    public function received(Exposed $at, Model $record, array $fields, array $sent): array
    {
        $lists = array_filter($fields, fn (Field $field): bool => $field instanceof ListField && array_key_exists($field->name(), $sent) && self::ofFields([$field]) !== []);
        if ($lists === [] || $at->representation() !== null || ! $this->gate->reads($at, $record)) {
            return $sent;
        }
        $given = [];
        $this->visit($at, $record, function (FileStorage $storage, mixed $value, string $path, string $field, bool $isShown) use ($at, $record, &$given): void {
            $given[$field] = [...$given[$field] ?? [], ...$isShown ? self::addresses($at, $record, $storage, $value, $path) : []];
        });

        return FormTree::map(array_values($lists), $sent, function (FieldAt $file) use ($given): array {
            $paths = $given[$file->place] ?? [];
            $taken = fn (mixed $text): mixed => is_string($text) ? $paths[$text] ?? $text : $text;

            return $file->field instanceof FileUpload ? [$file->field->name() => is_array($file->value) ? array_map($taken, $file->value) : $taken($file->value)] : [];
        });
    }

    /**
     * Each field and entry of the record's answer that holds files.
     *
     * @param  Closure(FileStorage, mixed, string, string, bool, Closure(list<string>): array<string, string>): void  $visit  Takes what the field holds, where the value is, where the field is whatever the item, whether the user sees the files, and what gives their names.
     */
    private function visit(Exposed $at, Model $record, Closure $visit): void
    {
        $infolist = $at->resource->resolveInfolist();
        if ($infolist !== null) {
            $this->visitEntries($at, $record, $infolist->entries, $this->entries->whole($at->resource, $infolist, $record), $visit);

            return;
        }
        $fields = $this->form->fields($at->resource, $record);
        if ($at->access->withheld !== []) {
            // A closure or a hook may read what the resource withholds, so the record speaks for itself.
            $fields = array_values(array_filter($fields, fn (Field $field): bool => $field instanceof FileUpload && ! $at->resource->withholds($field->name(), $field->column)));
            $values = $this->values->attributes($record, array_map(fn (Field $field): string => $field->name(), $fields));
        } else {
            $values = $this->values->form($at->resource, $record, $fields)->attributes;
        }
        $this->map($record, $fields, $values, function (FieldAt $file, bool $isShown, Model $holder) use ($visit): mixed {
            assert($file->field instanceof FileUpload);
            $visit($file->field->storage(), $file->value, $file->path, $file->place, $isShown, fn (array $paths): array => $this->files->namesIn($file->field, $paths, $file, $holder));

            return $file->value;
        });
    }

    /**
     * @param  Model|array<mixed>  $of
     * @param  list<Entry>  $entries
     * @param  Closure(FileStorage, mixed, string, string, bool, Closure(list<string>): array<string, string>): void  $visit
     */
    private function visitEntries(Exposed $at, Model|array $of, array $entries, EntryStates $states, Closure $visit, string $path = '', string $place = ''): void
    {
        foreach ($entries as $entry) {
            $name = $entry->name();
            $shown = $states->values->entries[$name] ?? null;
            if (! array_key_exists($name, $states->values->entries) || ! $at->tellsEntry($entry) || $path === '' && $at->resource->withholds($name, $entry->column)) {
                continue;
            }
            $storage = self::storage($entry);
            if ($storage !== null) {
                $names = $entry instanceof FileEntry ? $entry->names : null;
                $visit($storage, $this->held($of, $entry), $path.$name, $place.$name, $shown !== null && $shown !== [], fn (array $paths): array => match (true) {
                    $of instanceof Model && $entry instanceof FileEntry && $entry->column instanceof Computed => array_filter(array_column($entry->loadedOf($of), 'name', 'path'), is_string(...)),
                    $of instanceof Model => $this->files->names($names, $paths, $of),
                    default => FileSaves::namesOf($of[$names?->name()] ?? null, $paths),
                });
            } elseif ($entry instanceof RepeatableEntry && is_array($shown)) {
                foreach ($this->itemsOf($of, $entry) as $index => $item) {
                    if (($shown[$index] ?? null) instanceof EntryStates) {
                        $this->visitEntries($at, $item, $entry->entries(), $shown[$index], $visit, "{$path}{$name}.{$index}.", "{$place}{$name}.");
                    }
                }
            }
        }
    }

    /**
     * @param  Model|array<mixed>  $of
     * @return list<Model|array<mixed>>
     */
    public function itemsOf(Model|array $of, RepeatableEntry $entry): array
    {
        return RecordEntries::itemsOf($entry, $of instanceof Model && $entry->column instanceof Column ? $this->values->attributes($of, [$entry->column->name()]) : $of);
    }

    /**
     * The values with what the closure gives for each file field, in the items of the lists too.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @param  Closure(FieldAt, bool, Model): mixed  $change  Takes whether the user sees the files, by the policy of the related record that holds them, and that record.
     * @return array<string, mixed>
     */
    private function map(Model $record, array $fields, array $values, Closure $change, bool $isShown = true, string $path = '', string $place = ''): array
    {
        foreach ($fields as $field) {
            $name = $field->name();
            if (! array_key_exists($name, $values)) {
                continue;
            }
            if ($field instanceof FileUpload) {
                $values[$name] = $change(new FieldAt($field, $values[$name], $path.$name, $place.$name, $values), $isShown || $field->storage()->isPublic(), $record);
            } elseif ($field instanceof ListField && is_array($values[$name]) && self::ofFields([$field]) !== []) {
                $hasPolicy = RecordFiles::hasOwnPolicy($field);
                $rows = $hasPolicy ? $this->files->rowsOf($record, $field, $values[$name]) : [];
                $related = $hasPolicy ? $this->items->resourceOf($field) : null;
                $values[$name] = $field->map($values[$name], function (array $item, ItemForm $form, int|string $index) use ($record, $change, $isShown, $path, $place, $name, $field, $rows, $related): array {
                    $row = $rows[$index] ?? null;

                    /** @var array<string, mixed> $item */
                    return $this->map(
                        $row ?? $record,
                        $form->form->fields,
                        $item,
                        $change,
                        $related === null ? $isShown : $row !== null && $this->access->allows($related, 'view', $row),
                        $path.$name.($field instanceof RelatedRecord ? '.' : ".{$index}."),
                        $form->schemaPath($place.$name),
                    );
                }, keepsOthers: true);
            }
        }

        return $values;
    }

    /**
     * The address of each file that a field holds: its public one, or where the API serves a private one.
     *
     * @return array<string, string> The paths by address, in their order.
     */
    private static function addresses(Exposed $at, Model $record, FileStorage $storage, mixed $value, string $place): array
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;
        $addresses = [];
        foreach (is_array($value) ? array_values($value) : [$value] as $index => $path) {
            if (is_string($path) && $path !== '') {
                $addresses[$storage->isPublic() ? $storage->disk()->url($path) : $at->addressOf($record).'/'.ApiRoutes::FILES.'/'.rawurlencode(is_array($value) ? "{$place}.{$index}" : $place)] = $path;
            }
        }

        return $addresses;
    }

    /**
     * @param  array<string, string>  $addresses
     * @return string|list<string>|null As the field holds its files, in a list or alone.
     */
    private static function addressed(array $addresses, mixed $value): string|array|null
    {
        return is_iterable($value) || $value instanceof Arrayable ? array_keys($addresses) : array_key_first($addresses);
    }

    /**
     * @param  list<Lens>  $lenses
     * @return list<\Halogen\Resource<Model>> The resource, and its table through each lens.
     */
    private static function lists(Exposed $at, array $lenses): array
    {
        return [$at->resource, ...array_map(fn (Lens $lens): Resource => $at->resource->through($lens), $lenses)];
    }

    /**
     * @param  array<TableColumn>  $columns
     * @return list<ImageColumn> Those that show the files of a column of the record, from a disk.
     */
    private static function images(array $columns): array
    {
        return array_values(array_filter($columns, fn (TableColumn $column): bool => $column instanceof ImageColumn && $column->storage() !== null && $column->column instanceof Column));
    }

    /** @param Model|array<mixed> $of */
    private function held(Model|array $of, Entry $entry): mixed
    {
        return match (true) {
            $entry instanceof FileEntry && $entry->column instanceof Computed => $of instanceof Model ? array_column($entry->loadedOf($of), 'path') : null,
            $entry->column instanceof Computed => $of instanceof Model ? ($entry->column->state)($of) : null,
            ! $entry->column instanceof Column => null,
            $of instanceof Model => $this->values->attributes($of, [$entry->column->name()])[$entry->column->name()] ?? null,
            default => $of[$entry->column->name()] ?? null,
        };
    }

    /** The disk of the entry's files. An image without one is at a URL. */
    private static function storage(Entry $entry): ?FileStorage
    {
        return $entry instanceof ImageEntry || $entry instanceof FileEntry ? $entry->storage() : null;
    }

    /** @param string $position Of the file in a field that lists several, or empty. */
    private static function pathAt(mixed $value, string $position): ?string
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;
        $path = match (true) {
            $position === '' => $value,
            is_array($value) && ctype_digit($position) && strlen($position) < 10 => array_values($value)[(int) $position] ?? null,
            default => null,
        };

        return is_string($path) && $path !== '' ? $path : null;
    }
}
