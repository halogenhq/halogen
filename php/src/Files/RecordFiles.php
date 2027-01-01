<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\Action\Input;
use Halogen\Action\InputClass;
use Halogen\Eloquent\Column;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\FileUpload;
use Halogen\Form\FormTree;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Http\RelatedItems;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\FileDetails;
use Halogen\Schema\FileViewer;
use Halogen\Schema\Map;
use Halogen\Table\Computed;
use Halogen\Table\ImageColumn;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;

/**
 * The URLs of a record's files: those of the paths that the same response shows the user, and no other. A file that isn't
 * public has them only for a user who may view the record. Every page and answer that shows a file gets its URL here.
 *
 * @internal
 */
#[Scoped]
final readonly class RecordFiles
{
    public function __construct(private FileLinks $links, private ResourceAccess $access, private RelatedItems $items) {}

    /**
     * The files of a form's fields, by field and path.
     *
     * @param  Resource<*>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $values  What the form shows.
     * @return array{downloadUrls: Map<Map<string>>, fileUrls: Map<Map<string>>, fileDetails?: Map<Map<FileDetails>>}
     */
    public function ofForm(Resource $resource, ?Model $record, array $fields, array $values): array
    {
        [$urls, $downloads, $details] = $this->ofFields($resource, $record, $fields, $values);
        $isOpenable = array_any(iterator_to_array(FormTree::declared($fields)), fn (Field $field): bool => $field instanceof FileUpload && $field->isOpenable);

        return [
            'downloadUrls' => new Map(array_map(fn (array $links): Map => new Map($links), $downloads)),
            'fileUrls' => new Map(array_map(fn (array $links): Map => new Map($links), $urls)),
            ...($isOpenable ? ['fileDetails' => new Map(array_map(fn (array $files): Map => new Map($files), $details))] : []),
        ];
    }

    /**
     * @param  Resource<*>  $resource
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @return array{array<string, array<string, string>>, array<string, array<string, string>>, array<string, array<string, FileDetails>>} The URLs, those of the downloads and what a viewer opens, by the field's place.
     */
    private function ofFields(Resource $resource, ?Model $record, array $fields, array $values): array
    {
        if ($record === null) {
            return [[], [], []];
        }
        $urls = $downloads = $details = [];
        $canView = null;
        $related = array_filter($fields, self::hasOwnPolicy(...));
        foreach (FormTree::values(array_values(array_diff_key($fields, $related)), $values) as $at) {
            $field = $at->field;
            $paths = $field instanceof HoldsFiles ? $field->filesIn($at->value) : [];
            // Markdown keeps the public URLs of its images.
            if (! $field instanceof HoldsFiles || $field instanceof MarkdownEditor || $paths === []
                || ! $field->storage()->isPublic() && ! ($canView ??= $this->access->allows($resource, 'view', $record))) {
                continue;
            }
            $urls[$at->place] = ($urls[$at->place] ?? []) + self::each($paths, fn (string $path): string => $this->links->url($field->storage(), $path));
            if (! $field instanceof FileUpload) {
                continue;
            }
            $names = $this->namesIn($field, $paths, $at, $record);
            if ($field->isDownloadable) {
                $downloads[$at->place] = ($downloads[$at->place] ?? []) + self::each($paths, fn (string $path): string => $this->links->downloadUrl($field->storage(), $path, $names[$path] ?? null));
            }
            if ($field->isOpenable) {
                $details[$at->place] = ($details[$at->place] ?? []) + self::each($paths, fn (string $path): FileDetails => $this->links->details($field->storage(), $path, $names[$path] ?? null));
            }
        }
        // The related record's own policy says who sees its files.
        foreach ($related as $field) {
            foreach ($this->itemsOf($record, $field, $values[$field->name()] ?? null) as [$row, $item]) {
                $form = $field->itemForms()[0];
                $under = $form->schemaPath($field->name());
                [$ownUrls, $ownDownloads, $ownDetails] = $this->ofFields($this->items->resourceOf($field), $row, $form->fields, $form->values($item));
                foreach ($ownUrls as $place => $links) {
                    $urls[$under.$place] = ($urls[$under.$place] ?? []) + $links;
                }
                foreach ($ownDownloads as $place => $links) {
                    $downloads[$under.$place] = ($downloads[$under.$place] ?? []) + $links;
                }
                foreach ($ownDetails as $place => $files) {
                    $details[$under.$place] = ($details[$under.$place] ?? []) + $files;
                }
            }
        }

        return [$urls, $downloads, $details];
    }

    /**
     * Whether the field's items are related records, whose files this reads by each. A repeater without a private file
     * needs none of them.
     *
     * @phpstan-assert-if-true Repeater<*>|RelatedRecord $field
     */
    public static function hasOwnPolicy(Field $field): bool
    {
        return $field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson() && ! $field->isJoinTable
            && array_any(iterator_to_array(FormTree::declared([$field])), fn (Field $held): bool => $held instanceof HoldsFiles && ! $held->storage()->isPublic());
    }

    /**
     * @param  Repeater<*>|RelatedRecord  $field
     * @return list<array{Model, array<string, mixed>}> Each related record with the item that shows it.
     */
    private function itemsOf(Model $record, Repeater|RelatedRecord $field, mixed $value): array
    {
        if (! is_array($value) || $value === []) {
            return [];
        }
        $shown = [];
        foreach ($this->rowsOf($record, $field, $value) as $index => $row) {
            /** @var array<string, mixed> $item */
            $item = $field instanceof RelatedRecord ? $value : $value[$index];
            $shown[] = [$row, $item];
        }

        return $shown;
    }

    /**
     * The related record that each item shows, by the item's place in the list.
     *
     * @param  Repeater<*>|RelatedRecord  $field
     * @param  array<mixed>  $items
     * @return array<array-key, Model>
     */
    public function rowsOf(Model $record, Repeater|RelatedRecord $field, array $items): array
    {
        if ($field instanceof RelatedRecord) {
            return $field->manager === null ? $this->items->rows($record, $field) : [];
        }
        $key = (string) $field->keyName();
        $rows = [];
        foreach ($this->items->rows($record, $field) as $row) {
            $rows[RelatedItems::text($row->getAttribute($key))] = $row;
        }

        return array_filter(array_map(fn (mixed $item): ?Model => is_array($item) ? $rows[RelatedItems::text($item[$key] ?? null)] ?? null : null, $items));
    }

    /**
     * An item keeps the names of its files beside them, and a record has them in a column that no field may show.
     *
     * @param  list<string>  $paths
     * @return array<string, string>
     */
    public function namesIn(FileUpload $field, array $paths, FieldAt $at, Model $record): array
    {
        return $at->path === $field->name() || $field->names === null ? $this->names($field->names, $paths, $record) : FileSaves::namesOf($at->values[$field->names->name()] ?? null, $paths);
    }

    /**
     * What an image column or entry shows of the paths that its column holds. A column without a disk holds URLs. Without
     * a record, as a page has none, a file that isn't public shows to nobody.
     *
     * @param  Resource<*>|null  $resource
     * @return string|FileDetails|list<string|FileDetails>|null
     */
    public function images(?Resource $resource, ?Model $record, ImageColumn|ImageEntry $item, mixed $value): string|FileDetails|array|null
    {
        $storage = $item->storage();
        if ($storage !== null && ! $this->shows($storage, $resource, $record)) {
            return null;
        }
        $images = [];
        foreach (FileUpload::paths($value) as $path) {
            $image = $storage === null ? $path : $this->image($storage, $path, $item->isOpenable, $item instanceof ImageEntry && $item->checksFileExistence);
            if ($image !== null) {
                $images[] = $image;
            }
        }

        return is_iterable($value) ? $images : $images[0] ?? null;
    }

    /**
     * @param  Resource<*>|null  $resource
     * @param  Model|Input  $of  What holds the files, such as an item that the record lists.
     * @return list<FileDetails>
     */
    public function files(?Resource $resource, ?Model $record, FileEntry $entry, mixed $value, Model|Input $of): array
    {
        $storage = $entry->storage();
        if (! $this->shows($storage, $resource, $record)) {
            return [];
        }
        if ($entry->column instanceof Computed) {
            return $of instanceof Model ? array_map(fn (EntryFile $file): FileDetails => $this->links->details($storage, $file->path, $file->name), $entry->loadedOf($of)) : [];
        }
        $paths = FileUpload::paths($value);
        $names = $this->names($entry->names, $paths, $of);

        return array_map(fn (string $path): FileDetails => $this->links->details($storage, $path, $names[$path] ?? null), $paths);
    }

    /**
     * What an entry shows of a rich text, with the URLs of its images.
     *
     * @param  Resource<*>|null  $resource
     * @param  Model|null  $record  Null where the text isn't the record's own.
     */
    public function text(?Resource $resource, ?Model $record, TextEntry $entry, mixed $value): mixed
    {
        $storage = $entry->storage();
        $isShown = $storage !== null && $this->shows($storage, $resource, $record);

        return $entry->render($value, fn (string $path): ?string => $isShown ? $this->links->url($storage, $path) : null);
    }

    /**
     * @param  Column<*, mixed>|null  $column
     * @param  list<string>  $paths
     * @return array<string, string>
     */
    public function names(?Column $column, array $paths, Model|Input $of): array
    {
        if ($column === null || $of instanceof Model && in_array($column->name(), $of->getHidden(), true)) {
            return [];
        }

        $held = $of instanceof Model ? $of->getAttribute($column->name()) : (InputClass::values($of)[$column->name()] ?? null);

        return FileSaves::namesOf($held, $paths);
    }

    private function image(FileStorage $storage, string $path, bool $opens, bool $checks): string|FileDetails|null
    {
        if ($checks && ! $storage->disk()->fileExists($path)) {
            return null;
        }
        $details = $opens ? $this->links->details($storage, $path) : null;

        return $details?->viewer === FileViewer::Image ? $details : $this->links->url($storage, $path);
    }

    /** @param Resource<*>|null $resource */
    private function shows(FileStorage $storage, ?Resource $resource, ?Model $record): bool
    {
        return $storage->isPublic() || $resource !== null && $record !== null && $this->access->allows($resource, 'view', $record);
    }

    /**
     * @template TShown
     *
     * @param  list<string>  $paths
     * @param  callable(string): TShown  $show
     * @return array<string, TShown>
     */
    private static function each(array $paths, callable $show): array
    {
        /** @var array<string, TShown> */
        return array_combine($paths, array_map($show, $paths));
    }
}
