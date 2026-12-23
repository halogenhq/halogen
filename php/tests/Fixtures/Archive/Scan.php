<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\Input;

/** A scan as a paper lists it among others. */
final readonly class Scan implements Input
{
    public function __construct(public string $path = '', public string $name = '') {}
}
