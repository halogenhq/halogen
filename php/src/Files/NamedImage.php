<?php

declare(strict_types=1);

namespace Halogen\Files;

/** An image that a `loaded()` image column or entry shows, whose name is its text. A file without a picture has no URL, and shows as an icon. */
final readonly class NamedImage
{
    public function __construct(public string $name, public ?string $url = null) {}
}
