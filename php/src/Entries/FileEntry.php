<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\FileStorage;
use Halogen\Files\KeepsFiles;
use Halogen\Schema\FileEntry as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/**
 * Lists the files whose paths a column holds. An image, a PDF, audio and video open over the page, and any other file
 * downloads. The server tells them apart by the first bytes of each, so an entry reads its files. It needs a `disk()`.
 */
final class FileEntry extends Entry
{
    use KeepsFiles;

    /**
     * @internal
     *
     * @var Column<Model, mixed>|null
     */
    public private(set) ?Column $names = null;

    /** @param Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Names the files as `FileUpload::storeFileNamesIn()` kept them, in place of their paths' ends.
     *
     * @param  Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>>  $column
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

    public function problems(): array
    {
        return array_values(array_filter([
            $this->storage === null ? 'lists files that it reads from no disk: name it with disk().' : $this->storage->problem(),
            $this->names !== null && $this->names->model() !== $this->column->model() ? 'names its files from a column of another model.' : null,
        ]));
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base());
    }

    /** @internal */
    public function storage(): FileStorage
    {
        return $this->storage ?? new FileStorage;
    }
}
