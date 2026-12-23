<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\Input;

final readonly class Invite implements Input
{
    public function __construct(public string $title, public ?string $invite_code) {}
}
