<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Campus;

use Halogen\Action\Input;

final readonly class Cover implements Input
{
    public function __construct(public ?string $cover) {}
}
