<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Action\Input;

final readonly class SectionFilters implements Input
{
    public function __construct(public string $section) {}
}
