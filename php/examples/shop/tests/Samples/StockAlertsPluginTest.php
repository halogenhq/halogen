<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-extensions/1
use App\Plugins\StockAlertsServiceProvider;
use Docs\Plugins\Added\AdminPanelProvider;
use Tests\ServesPanel;
use Tests\TestCase;

it('checks the Stock alerts plugin', function () {
    /** @var TestCase $this */
    $this->assertPluginConforms('stock-alerts');
});
// #endregion test-and-deploy/test-extensions/1

beforeEach(function () {
    app()->register(StockAlertsServiceProvider::class);
    ServesPanel::serve(AdminPanelProvider::class);
});
