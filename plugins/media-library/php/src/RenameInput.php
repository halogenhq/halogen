<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Input;

final readonly class RenameInput implements Input
{
    public function __construct(public string $name = '') {}
}
