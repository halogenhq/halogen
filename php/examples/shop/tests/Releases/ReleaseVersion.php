<?php

declare(strict_types=1);

namespace Tests\Releases;

use Halogen\Action\Input;

final readonly class ReleaseVersion implements Input
{
    public function __construct(public string $version) {}
}
