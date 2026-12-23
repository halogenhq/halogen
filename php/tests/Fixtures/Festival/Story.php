<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Action\Input;

final readonly class Story implements Input
{
    public function __construct(public ?int $band_id = null, public ?string $title = null) {}
}
