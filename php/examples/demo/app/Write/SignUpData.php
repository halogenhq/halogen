<?php

declare(strict_types=1);

namespace App\Write;

use Halogen\Action\Input;

final readonly class SignUpData implements Input
{
    public function __construct(public string $name, public string $email) {}
}
