<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

final readonly class CopyCategoryInput implements Input
{
    /** @param list<int> $posts */
    public function __construct(public array $posts) {}
}
