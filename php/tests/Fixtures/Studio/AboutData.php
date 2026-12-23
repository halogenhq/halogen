<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Action\Input;

final readonly class AboutData implements Input
{
    public function __construct(public string $release = '1.0') {}
}
