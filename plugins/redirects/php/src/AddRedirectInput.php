<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Halogen\Action\Input;

final readonly class AddRedirectInput implements Input
{
    public function __construct(public string $to_path, public RedirectStatus $status) {}
}
