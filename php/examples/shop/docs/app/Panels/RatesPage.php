<?php

declare(strict_types=1);

namespace Docs\Panels;

// #region panels/index/multiple-panels-7
use Halogen\Attributes\Slug;

#[Slug('rates')]
final class RatesPage extends SettingsPage
{
    public function navigationLabel(): string
    {
        return 'Rates';
    }
}
// #endregion panels/index/multiple-panels-7
