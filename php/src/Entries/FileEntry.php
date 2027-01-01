<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\EntryFile;
use Halogen\Files\FileStorage;
use Halogen\Files\KeepsFiles;
use Halogen\Form\ShownForm;
use Halogen\Schema\EntryBase;
use Halogen\Schema\FileEntry as Schema;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/**
 * Lists the files whose paths a column holds, or that `loaded()` gives the record. An image, a PDF, audio and video open
 * over the page, and any other file downloads. The server tells them apart by the first bytes of each, so an entry reads
 * its files. It needs a `disk()`.
 */
final class FileEntry extends Entry
{
    use KeepsFiles;

    /**
     * @internal
     *
     * @var Column<*, mixed>|null
     */
    public private(set) ?Column $names = null;

    /** @param Column<*, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Lists the files that a call loads for the record, by its key, such as the documents of an invoice, which rows of their
     * own keep.
     *
     * @template TModel of Model
     *
     * @param  Closure(EloquentCollection<int, TModel>): iterable<array-key, iterable<EntryFile>>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        return new self(Computed::loaded($name, $load));
    }

    /**
     * Names the files as `FileUpload::storeFileNamesIn()` kept them, in place of their paths' ends.
     *
     * @param  Column<*, string|array<mixed>|Collection<array-key, mixed>>  $column
     */
    public function fileNames(Column $column): self
    {
        $this->names = $column;

        return $this;
    }

    public function accepts(): array
    {
        return [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        return array_values(array_filter([
            ...parent::problems(),
            $this->storage === null ? 'lists files that it reads from no disk: name it with disk().' : $this->storage->problem(),
            match (true) {
                $this->names === null => null,
                $this->column instanceof Computed => 'loads files with names of their own: leave out fileNames().',
                default => $this->column instanceof Column && $this->names->model() === $this->column->model() ? null : 'names its files from a column of another model.',
            },
        ]));
    }

    /**
     * @internal
     *
     * @return list<EntryFile> What `loaded()` gives the record.
     */
    public function loadedOf(Model $record): array
    {
        /** @var iterable<EntryFile>|null $files */
        $files = $this->column instanceof Computed ? ($this->column->state)($record) : null;

        return is_iterable($files) ? array_map(fn (EntryFile $file): EntryFile => $file, iterator_to_array($files, false)) : [];
    }

    /** @internal */
    public function storage(): FileStorage
    {
        return $this->storage ?? new FileStorage;
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base);
    }
}
