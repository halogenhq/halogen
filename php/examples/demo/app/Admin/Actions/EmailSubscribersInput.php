<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\Input;

final readonly class EmailSubscribersInput implements Input
{
    public function __construct(public string $subject, public string $message) {}
}
