<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\ShowsImages;
use Halogen\Schema\ImageEntry as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Shows the image at the URL that the column holds, or the file of a `disk()` whose path it holds. A list shows each. It needs `alt()` or `decorative()`. */
final class ImageEntry extends Entry
{
    use ShowsImages;

    /** @internal */
    public private(set) bool $checksFileExistence = false;

    /** @param Column<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /** The height of each image. */
    public function size(int $pixels): self
    {
        $this->height = $pixels;

        return $this;
    }

    /** Leaves out an image whose file the disk lacks, which the `defaultUrl()` or the placeholder then stands in for. */
    public function checkFileExistence(): self
    {
        $this->checksFileExistence = true;

        return $this;
    }

    public function accepts(): array
    {
        return $this->showsList() ? [ValueKind::Json] : [ValueKind::Text, ValueKind::Json];
    }

    public function problems(): array
    {
        return [
            ...$this->imageProblems(),
            ...($this->checksFileExistence && $this->storage === null ? ['checks files that it reads from no disk: name it with disk().'] : []),
        ];
    }

    public function toSchema(): Schema
    {
        return new Schema($this->base(), ...$this->imageProperties());
    }
}
