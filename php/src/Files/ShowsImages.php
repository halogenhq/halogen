<?php

declare(strict_types=1);

namespace Halogen\Files;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\NamedImage as Schema;
use Halogen\Table\Computed;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

/**
 * What an image column and an image entry share.
 *
 * @internal
 */
trait ShowsImages
{
    use KeepsFiles;

    private const int MAX_RING = 8;

    private ?string $alt = null;

    private bool $isDecorative = false;

    private bool $isCircular = false;

    private bool $isSquare = false;

    private ?int $height = null;

    private ?int $width = null;

    /** @internal */
    public private(set) bool $isOpenable = false;

    private ?string $defaultUrl = null;

    private bool $isStacked = false;

    private ?int $limit = null;

    private ?int $ring = null;

    private ?int $overlap = null;

    private bool $wraps = false;

    /** What each image shows, for a reader who doesn't see it. */
    public function alt(string $alt): static
    {
        $this->alt = $alt;

        return $this;
    }

    /** Leaves the images without a text, where the text around them says what they show. */
    public function decorative(): static
    {
        $this->isDecorative = true;

        return $this;
    }

    public function circular(): static
    {
        $this->isCircular = true;

        return $this;
    }

    public function square(): static
    {
        $this->isSquare = true;

        return $this;
    }

    /** Without one, an image keeps its shape at its height. */
    public function imageWidth(int $pixels): static
    {
        $this->width = $pixels;

        return $this;
    }

    /** Opens each image over the page, where the user zooms and downloads it. It reads each file, and one that is no image by its content, or an SVG, only shows. */
    public function openable(): static
    {
        $this->isOpenable = true;

        return $this;
    }

    /** The image of a record without one. */
    public function defaultUrl(string $url): static
    {
        $this->defaultUrl = $url;

        return $this;
    }

    /** Overlaps the images of a list. */
    public function stacked(): static
    {
        $this->isStacked = true;

        return $this;
    }

    /** Shows the first images of a list, and how many more there are. */
    public function limit(int $images): static
    {
        $this->limit = $images;

        return $this;
    }

    /** The width of the ring around each stacked image, up to 8 pixels. */
    public function ring(int $pixels): static
    {
        $this->ring = $pixels;

        return $this;
    }

    /** How far each stacked image covers the one before it, in pixels. */
    public function overlap(int $pixels): static
    {
        $this->overlap = $pixels;

        return $this;
    }

    /** Wraps the images of a list onto more lines. */
    public function wrap(): static
    {
        $this->wraps = true;

        return $this;
    }

    /** @internal Null for a column that holds URLs. */
    public function storage(): ?FileStorage
    {
        return $this->storage;
    }

    /**
     * What the loader answers, as the browser gets it. A record that it leaves out has no images.
     *
     * @template TModel of Model
     *
     * @param  Closure(Collection<int, TModel>): iterable<array-key, iterable<NamedImage>>  $load
     * @return Closure(Collection<int, TModel>): iterable<array-key, list<Schema>>
     */
    private static function named(Closure $load): Closure
    {
        $shown = fn (NamedImage $image): Schema => new Schema($image->name, $image->url ?? Absent::Property, $image->caption ?? Absent::Property);

        return fn (Collection $records): iterable => array_map(
            fn (iterable $images): array => array_map($shown, iterator_to_array($images, false)),
            iterator_to_array($load($records)),
        ) + array_fill_keys($records->modelKeys(), []);
    }

    private function showsList(): bool
    {
        return $this->isStacked || $this->wraps || $this->limit !== null || $this->ring !== null || $this->overlap !== null;
    }

    /** @return list<string> */
    private function imageProblems(): array
    {
        $disk = $this->storage?->problem();
        $isNamed = $this->column instanceof Computed;

        return array_keys(array_filter([
            'has images without a text: call alt(), or decorative() where the page says what they show.' => $this->alt === null && ! $this->isDecorative && ! $isNamed,
            'has images with a text that are decorative() too. Keep one.' => $this->alt !== null && $this->isDecorative,
            'has a size or a limit() under one.' => array_any([$this->height, $this->width, $this->limit], fn (?int $count): bool => $count !== null && $count < 1),
            'has a ring() outside of 0 to 8 pixels, or an overlap() under 0.' => ($this->ring ?? 0) < 0 || $this->ring > self::MAX_RING || ($this->overlap ?? 0) < 0,
            'opens images that it reads from no disk: name it with disk().' => $this->isOpenable && $this->storage === null && ! $isNamed,
            'loads images with URLs of their own, which no disk() holds: leave out disk(), visibility() and openable().' => $isNamed && ($this->isOpenable || $this->storage !== null),
            (string) $disk => $disk !== null,
        ]));
    }

    /**
     * The properties that both schemas have.
     *
     * @return array{alt: string|Absent, circular: bool|Absent, decorative: bool|Absent, defaultUrl: string|Absent, imageWidth: int|Absent, limit: int|Absent, openable: bool|Absent, overlap: int|Absent, ring: int|Absent, size: int|Absent, square: bool|Absent, stacked: bool|Absent, wrap: bool|Absent}
     */
    private function imageProperties(): array
    {
        return [
            'alt' => $this->alt ?? Absent::Property,
            'circular' => $this->isCircular ?: Absent::Property,
            'decorative' => $this->isDecorative ?: Absent::Property,
            'defaultUrl' => $this->defaultUrl ?? Absent::Property,
            'imageWidth' => $this->width ?? Absent::Property,
            'limit' => $this->limit ?? Absent::Property,
            'openable' => $this->isOpenable ?: Absent::Property,
            'overlap' => $this->overlap ?? Absent::Property,
            'ring' => $this->ring ?? Absent::Property,
            'size' => $this->height ?? Absent::Property,
            'square' => $this->isSquare ?: Absent::Property,
            'stacked' => $this->isStacked ?: Absent::Property,
            'wrap' => $this->wraps ?: Absent::Property,
        ];
    }
}
