<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(public string $name, public string $email, public ?string $avatar = null, public ?string $avatar_name = null) {}
}
