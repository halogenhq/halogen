<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\CardRole;
use Halogen\Schema\ImageColumn as Schema;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;

/** Shows the image at the URL that the column holds, or those of a list. It needs `alt()` or `decorative()`. */
final class ImageColumn extends Column
{
    private ?string $alt = null;

    private bool $isDecorative = false;

    private bool $isCircular = false;

    private ?int $height = null;

    private ?string $defaultUrl = null;

    private bool $isStacked = false;

    private ?int $limit = null;

    /** @param ModelColumn<Model, string|array<mixed>|Collection<array-key, mixed>> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /** @param RelatedColumn<*, string> $column */
    public static function relationship(RelatedColumn $column): self
    {
        return new self($column);
    }

    /** What each image shows, for a reader who doesn't see it. */
    public function alt(string $alt): self
    {
        $this->alt = $alt;

        return $this;
    }

    /** Leaves the images without a text, where the row says what they show. */
    public function decorative(): self
    {
        $this->isDecorative = true;

        return $this;
    }

    public function circular(): self
    {
        $this->isCircular = true;

        return $this;
    }

    public function imageHeight(int $pixels): self
    {
        $this->height = $pixels;

        return $this;
    }

    /** The image of a record without one. */
    public function defaultUrl(string $url): self
    {
        $this->defaultUrl = $url;

        return $this;
    }

    /** Overlaps the images of a list. */
    public function stacked(): self
    {
        $this->isStacked = true;

        return $this;
    }

    /** Shows the first images of a list, and how many more there are. */
    public function limit(int $images): self
    {
        $this->limit = $images;

        return $this;
    }

    public function accepts(): array
    {
        return $this->isList() && $this->column instanceof ModelColumn ? [ValueKind::Json] : [ValueKind::Text, ValueKind::Json];
    }

    public function problems(): array
    {
        return array_keys(array_filter([
            'has images without a text: call alt(), or decorative() where the row says what they show.' => $this->alt === null && ! $this->isDecorative,
            'has images with a text that are decorative() too. Keep one.' => $this->alt !== null && $this->isDecorative,
            'has an imageHeight() of no pixels.' => $this->height !== null && $this->height < 1,
            'has a limit() of no images.' => $this->limit !== null && $this->limit < 1,
            ...array_fill_keys(parent::problems(), true),
        ]));
    }

    public function toSchema(CardRole|Absent $card): Schema
    {
        return new Schema(
            $this->base($card),
            alt: $this->alt ?? Absent::Property,
            circular: $this->isCircular ?: Absent::Property,
            decorative: $this->isDecorative ?: Absent::Property,
            defaultUrl: $this->defaultUrl ?? Absent::Property,
            limit: $this->limit ?? Absent::Property,
            size: $this->height ?? Absent::Property,
            stacked: $this->isStacked ?: Absent::Property,
        );
    }

    private function isList(): bool
    {
        return $this->isStacked || $this->limit !== null;
    }
}
