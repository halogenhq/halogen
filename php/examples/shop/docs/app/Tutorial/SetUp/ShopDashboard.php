<?php

declare(strict_types=1);

namespace Docs\Tutorial\SetUp;

// #region getting-started/tutorial/set-up-12
use Halogen\Dashboard;

class ShopDashboard extends Dashboard
{
    // The panel's home.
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
// #endregion getting-started/tutorial/set-up-12
