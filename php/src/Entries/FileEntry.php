<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\FileStorage;
use Halogen\Files\KeepsFiles;
use Halogen\Form\ShownForm;
use Halogen\Schema\EntryBase;
use Halogen\Schema\FileEntry as Schema;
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
     * @var Column<*, mixed>|null
     */
    public private(set) ?Column $names = null;

    /** @param Column<*, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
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
            $this->names !== null && ! ($this->column instanceof Column && $this->names->model() === $this->column->model()) ? 'names its files from a column of another model.' : null,
        ]));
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
