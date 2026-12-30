<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Ai\ProgramOperation;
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
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceAccess;
use Halogen\Schema\EntryStates;
use Halogen\Table\Computed;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;

/**
 * The files that a program downloads of a record, each by its place as validation writes it: `cover`, `slides.0` or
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
            : self::ofEntries(array_values(array_filter($infolist->entries, fn (Entry $entry): bool => self::reads($at, $entry))));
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
        $segments = explode('.', $place);
        $infolist = $at->resource->resolveInfolist();
        if ($infolist !== null) {
            return $this->inEntries($at, $record, $infolist->entries, $this->entries->whole($at->resource, $infolist, $record), $segments);
        }
        $fields = $this->form->fields($at->resource, $record);
        if ($at->access->withheld !== []) {
            // A closure or a hook may read what the resource withholds, so the record speaks for itself.
            $fields = array_values(array_filter($fields, fn (Field $field): bool => $field instanceof FileUpload && ! $at->resource->withholds($field->name(), $field->column)));
            $values = $this->values->attributes($record, array_map(fn (Field $field): string => $field->name(), $fields));
        } else {
            $values = $this->values->form($at->resource, $record, $fields)->attributes;
        }

        return $this->inFields($at, $record, $fields, $values, $place);
    }

    /**
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     */
    private function inFields(Exposed $at, Model $record, array $fields, array $values, string $place): ?HeldFile
    {
        foreach (FormTree::values($fields, $values) as $one) {
            if (! $one->field instanceof FileUpload || $place !== $one->path && ! str_starts_with($place, "{$one->path}.")) {
                continue;
            }
            $path = self::pathAt($one->value, $place === $one->path ? [] : explode('.', substr($place, strlen($one->path) + 1)));
            if ($path === null || ! $this->isShown($record, $fields, $one->field->storage(), $one->path)) {
                return null;
            }

            return new HeldFile($one->field->storage(), $path, $this->files->namesIn($one->field, [$path], $one, $record)[$path] ?? null);
        }

        return null;
    }

    /**
     * Whether the policy of a related record that a layout edits lets the user see its file.
     *
     * @param  list<Field>  $fields
     */
    private function isShown(Model $record, array $fields, FileStorage $storage, string $path): bool
    {
        if ($storage->isPublic()) {
            return true;
        }
        foreach ($fields as $field) {
            if (! $field instanceof RelatedRecord || $field->manager !== null || ! str_starts_with($path, "{$field->name()}.")) {
                continue;
            }
            $related = $this->items->one($record, $field);

            return $related !== null
                && $this->access->allows($this->items->resourceOf($field), 'view', $related)
                && $this->isShown($related, $field->itemForms()[0]->fields, $storage, substr($path, strlen($field->name()) + 1));
        }

        return true;
    }

    /**
     * @param  Model|array<mixed>  $of  The record, or the item of a list that it shows.
     * @param  list<Entry>  $entries
     * @param  list<string>  $place
     */
    private function inEntries(Exposed $at, Model|array $of, array $entries, EntryStates $states, array $place, bool $isItem = false): ?HeldFile
    {
        $name = array_shift($place);
        $shown = $states->values->entries[$name] ?? null;
        // What a policy keeps from the user has no state, or an empty one.
        if ($name === null || $shown === null || $shown === []) {
            return null;
        }
        foreach ($entries as $entry) {
            if ($entry->name() !== $name || ! self::reads($at, $entry) || ! $isItem && $at->resource->withholds($name, $entry->column)) {
                continue;
            }
            $storage = self::storage($entry);
            $path = $storage === null ? null : self::pathAt($this->held($of, $entry), $place);
            if ($storage !== null && $path !== null) {
                $names = $entry instanceof FileEntry ? $entry->names : null;

                return new HeldFile($storage, $path, ($of instanceof Model ? $this->files->names($names, [$path], $of) : FileSaves::namesOf($of[$names?->name()] ?? null, [$path]))[$path] ?? null);
            }
            $index = self::position($place[0] ?? null);
            if (! $entry instanceof RepeatableEntry || $index === null || ! is_array($shown) || ! ($shown[$index] ?? null) instanceof EntryStates) {
                continue;
            }
            $held = $of instanceof Model && $entry->column instanceof Column ? $this->values->attributes($of, [$entry->column->name()]) : $of;

            return $this->inEntries($at, RecordEntries::itemsOf($entry, $held)[$index] ?? [], $entry->entries(), $shown[$index], array_slice($place, 1), isItem: true);
        }

        return null;
    }

    /** @param Model|array<mixed> $of */
    private function held(Model|array $of, Entry $entry): mixed
    {
        return match (true) {
            $entry->column instanceof Computed => $of instanceof Model ? ($entry->column->state)($of) : null,
            ! $entry->column instanceof Column => null,
            $of instanceof Model => $this->values->attributes($of, [$entry->column->name()])[$entry->column->name()] ?? null,
            default => $of[$entry->column->name()] ?? null,
        };
    }

    /** Whether a program reads the entry, which may show what a column that the resource withholds is behind. */
    private static function reads(Exposed $at, Entry $entry): bool
    {
        return ! ($entry->column instanceof Computed && $at->access->withheld !== []);
    }

    /** The disk of the entry's files. An image without one is at a URL. */
    private static function storage(Entry $entry): ?FileStorage
    {
        return $entry instanceof ImageEntry || $entry instanceof FileEntry ? $entry->storage() : null;
    }

    /** @param list<string> $rest */
    private static function pathAt(mixed $value, array $rest): ?string
    {
        $value = $value instanceof Arrayable ? $value->toArray() : $value;
        $index = self::position($rest[0] ?? null);
        $path = match (true) {
            $rest === [] => $value,
            count($rest) === 1 && $index !== null && is_array($value) => array_values($value)[$index] ?? null,
            default => null,
        };

        return is_string($path) && $path !== '' ? $path : null;
    }

    private static function position(?string $written): ?int
    {
        return $written !== null && ctype_digit($written) && strlen($written) < 10 ? (int) $written : null;
    }
}
