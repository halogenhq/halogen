<?php

declare(strict_types=1);

namespace Docs\Tutorial\SetUp;

// #region getting-started/tutorial/set-up-12
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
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
// #endregion getting-started/tutorial/set-up-12
