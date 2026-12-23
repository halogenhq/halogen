<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-extensions/2
use App\Plugins\StockAlertsServiceProvider;
use Docs\Testing\SuppliersPanelProvider;
use Tests\TestCase;

it('checks the plugin in the suppliers panel', function () {
    /** @var TestCase $this */
    app()->register(StockAlertsServiceProvider::class);
    app()->register(SuppliersPanelProvider::class);

    $this->assertPluginConforms('stock-alerts', panel: 'suppliers');
});
// #endregion test-and-deploy/test-extensions/2
