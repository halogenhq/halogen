<?php

declare(strict_types=1);

namespace Docs\Tenancy\Pages;

use Halogen\Action\Input;

final readonly class EditStoreProfileData implements Input
{
    public function __construct(public string $name = '') {}
}
