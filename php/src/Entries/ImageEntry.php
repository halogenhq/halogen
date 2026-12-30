<?php

declare(strict_types=1);

namespace Halogen\Entries;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\NamedImage;
use Halogen\Files\ShowsImages;
use Halogen\Form\ShownForm;
use Halogen\Schema\EntryBase;
use Halogen\Schema\ImageEntry as Schema;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Shows the image at the URL that the column holds, or the file of a `disk()` whose path it holds. A list shows each. It needs `alt()` or `decorative()`. */
final class ImageEntry extends Entry
{
    use ShowsImages;

    /** @internal */
    public private(set) bool $checksFileExistence = false;

    /** @param Column<*, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(Column $column): self
    {
        return new self($column);
    }

    /**
     * Shows the images that a call loads for the record, by its key, such as the media of a collection. Each image's name is
     * its text. An image column takes the same closure.
     *
     * @template TModel of Model
     *
     * @param  Closure(EloquentCollection<int, TModel>): iterable<array-key, iterable<NamedImage>>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        return new self(Computed::loaded($name, self::named($load)));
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

    /** @internal */
    public function problems(): array
    {
        return [
            ...parent::problems(),
            ...$this->imageProblems(),
            ...($this->checksFileExistence && $this->storage === null ? [$this->column instanceof Computed
                ? 'loads images with URLs of their own, whose files it can\'t check: leave out checkFileExistence().'
                : 'checks files that it reads from no disk: name it with disk().'] : []),
        ];
    }

    /** @internal */
    protected function draw(EntryBase $base, ShownForm $form): Schema
    {
        return new Schema($base, ...$this->imageProperties());
    }
}
