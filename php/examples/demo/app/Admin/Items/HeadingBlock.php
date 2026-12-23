<?php

declare(strict_types=1);

namespace App\Admin\Items;

use Halogen\Action\Input;

final readonly class HeadingBlock implements Input
{
    public function __construct(public string $content) {}
}
