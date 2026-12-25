<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
final class Home extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [];
    }
}
