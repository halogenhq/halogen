<?php

declare(strict_types=1);

namespace Docs\Tenancy\Pages;

// #region users-and-access/tenant-pages/3
use Halogen\Action\Input;

final readonly class RegisterStoreData implements Input
{
    public function __construct(public string $name = '', public string $slug = '') {}
}
// #endregion users-and-access/tenant-pages/3
