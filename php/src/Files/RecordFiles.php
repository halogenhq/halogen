<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\FileDetails;
use Halogen\Schema\FileViewer;
use Halogen\Schema\Map;
use Halogen\Table\ImageColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * The URLs of a record's files: those of the paths that the same response shows the user, and no other. A file that isn't
 * public has them only for a user who may view the record. Every page and answer that shows a file gets its URL here.
 *
 * @internal
 */
final readonly class RecordFiles
{
    public function __construct(private FileLinks $links, private ResourceAccess $access) {}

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
        $fields = array_filter($fields, fn (Field $field): bool => $field instanceof FileUpload);
        $urls = $downloads = $details = [];
        foreach ($fields as $field) {
            $paths = FileUpload::paths($values[$field->name()] ?? null);
            if ($record === null || $paths === [] || ! $this->shows($field->storage(), $resource, $record)) {
                continue;
            }
            $names = $this->names($field->names, $paths, $record);
            $urls[$field->name()] = new Map(self::each($paths, fn (string $path): string => $this->links->url($field->storage(), $path)));
            if ($field->isDownloadable) {
                $downloads[$field->name()] = new Map(self::each($paths, fn (string $path): string => $this->links->downloadUrl($field->storage(), $path, $names[$path] ?? null)));
            }
            if ($field->isOpenable) {
                $details[$field->name()] = new Map(self::each($paths, fn (string $path): FileDetails => $this->links->details($field->storage(), $path, $names[$path] ?? null)));
            }
        }

        return [
            'downloadUrls' => new Map($downloads),
            'fileUrls' => new Map($urls),
            ...(array_any($fields, fn (FileUpload $field): bool => $field->isOpenable) ? ['fileDetails' => new Map($details)] : []),
        ];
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
        $paths = FileUpload::paths($value);
        $names = $this->names($entry->names, $paths, $of);

        return array_map(fn (string $path): FileDetails => $this->links->details($storage, $path, $names[$path] ?? null), $paths);
    }

    /**
     * @param  Column<*, mixed>|null  $column
     * @param  list<string>  $paths
     * @return array<string, string>
     */
    private function names(?Column $column, array $paths, Model|Input $of): array
    {
        return $column === null || $of instanceof Model && in_array($column->name(), $of->getHidden(), true) ? [] : FileSaves::namesOf($column, $paths, $of);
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
