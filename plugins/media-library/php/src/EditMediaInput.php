<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Input;

final readonly class EditMediaInput implements Input
{
    /** @param array<string, mixed> $texts The `properties` by their keys, and whether the image is `decorative`. */
    public function __construct(public string $name = '', public array $texts = []) {}
}
