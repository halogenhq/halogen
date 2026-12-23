<?php

declare(strict_types=1);

namespace Docs\Panels;

// #region panels/index/multiple-panels-7
final class RatesPage extends SettingsPage
{
    public function slug(): string
    {
        return 'rates';
    }

    public function navigationLabel(): string
    {
        return 'Rates';
    }
}
// #endregion panels/index/multiple-panels-7
