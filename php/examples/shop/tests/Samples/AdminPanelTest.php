<?php

namespace Tests\Samples;

// #region getting-started/tutorial-ship/tests-1
// #region test-and-deploy/set-up-tests/smoke-tests-3
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class AdminPanelTest extends TestCase
{
    use InteractsWithPanels, RefreshDatabase;

    // Each field and column against its model, its policy and the migrated tables.
    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots('admin');
    }
}
// #endregion test-and-deploy/set-up-tests/smoke-tests-3
// #endregion getting-started/tutorial-ship/tests-1
