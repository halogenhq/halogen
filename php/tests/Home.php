<?php

declare(strict_types=1);

namespace Halogen\Health\Tests;

use Halogen\Dashboard;

final class Home extends Dashboard
{
    public function slug(): string
    {
        return '';
    }

    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [];
    }
}
