<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\Action\Input;

final readonly class ReleaseData implements Input
{
    public function __construct(public string $version = '1.0', public string $notes = '', public ?string $cover = null) {}
}
