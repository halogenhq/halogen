<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

final readonly class NewPublication implements Input
{
    public function __construct(public string $name = '', public string $slug = '', public ?string $tagline = null) {}
}
