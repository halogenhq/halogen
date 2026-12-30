<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\ImagePrime as Schema;

/** An image between the fields. */
final class Image extends Layout
{
    use TakesPlace;

    private int|Absent $width = Absent::Property;

    private int|Absent $height = Absent::Property;

    private function __construct(private readonly string $url, private readonly string|Absent $alt) {}

    /** @param string $alt What the image shows, for a screen reader. */
    public static function make(string $url, string $alt): self
    {
        return new self($url, $alt);
    }

    /** An image that tells nothing that the text beside it doesn't, which a screen reader passes by. */
    public static function decorative(string $url): self
    {
        return new self($url, Absent::Property);
    }

    /** In pixels. */
    public function width(int $width): self
    {
        $this->width = $width;

        return $this;
    }

    /** In pixels. */
    public function height(int $height): self
    {
        $this->height = $height;

        return $this;
    }

    /** @internal */
    public function misuses(): array
    {
        return array_keys(array_filter([
            "The image [{$this->url}] has a width below 0." => is_int($this->width) && $this->width < 0,
            "The image [{$this->url}] has a height below 0." => is_int($this->height) && $this->height < 0,
        ]));
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            url: $this->url,
            visibility: $this->shown->toSchema(),
            alt: $this->alt,
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            imageHeight: $this->height,
            imageWidth: $this->width,
        );
    }
}
