<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Files\NamedImage;
use Halogen\Files\ShowsImages;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\ImageColumn as Schema;
use Illuminate\Database\Eloquent\Collection as EloquentCollection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Shows the image at the URL that the column holds, or the file of a `disk()` whose path it holds. A list shows each. It needs `alt()` or `decorative()`. */
final class ImageColumn extends Column
{
    use LinksCells, ShowsImages;

    /** @param ModelColumn<Model, string|array<array-key, mixed>|Collection<covariant array-key, covariant mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** @param RelatedColumn<*, string> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /**
     * Shows the images that one call loads for all the records of a page, by their keys, such as the media of a collection.
     * Each image's name is its text. They load after the page shows.
     *
     * @template TModel of Model
     *
     * @param  Closure(EloquentCollection<int, TModel>): iterable<array-key, iterable<NamedImage>>  $load
     */
    public static function loaded(string $name, Closure $load): self
    {
        $column = new self(new Computed($name, fn (): null => null));
        [$column->load, $column->isLazy] = [self::named($load), true];

        return $column;
    }

    /** Heads the card that a narrow list shows of each record with the image. */
    public function cardImage(): self
    {
        $this->card = CardRole::Image;

        return $this;
    }

    public function imageHeight(int $pixels): self
    {
        $this->height = $pixels;

        return $this;
    }

    public function imageSize(int $pixels): self
    {
        return $this->imageHeight($pixels)->imageWidth($pixels);
    }

    public function accepts(): array
    {
        return $this->showsList() && $this->column instanceof ModelColumn ? [ValueKind::Json] : [ValueKind::Text, ValueKind::Json];
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            ...array_fill_keys([...parent::problems(), ...$this->imageProblems()], true),
            'has openUrlInNewTab() without a URL: call urlUsing().' => $this->opensInNewTab && $this->url === null,
            'has images that open over the page and link to a URL: drop openable() or urlUsing().' => $this->isOpenable && $this->url !== null,
            'links images that are decorative(), and a link needs a name: call alt() in its place.' => $this->isDecorative && $this->url !== null,
            // The policy of the list's record says nothing of who sees the related one's files.
            'shows a related record\'s private files, which its own policy decides on. Show them in a list of their own.' => $this->column instanceof RelatedColumn && $this->storage?->isPublic() === false,
        ]));
    }

    /** @internal */
    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema($this->base($card), ...$this->imageProperties(), lazy: $this->isLazy ?: Absent::Property, openUrlInNewTab: $this->opensInNewTab ?: Absent::Property);
    }
}
