<?php

namespace Tests\Samples;

// #region getting-started/tutorial-ship/tests-1
// #region test-and-deploy/set-up-tests/smoke-tests-3
// #region getting-started/how-it-works/type-safety-8
// #region reference/boot-errors/2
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
// #endregion reference/boot-errors/2
// #endregion getting-started/how-it-works/type-safety-8
// #endregion test-and-deploy/set-up-tests/smoke-tests-3
// #endregion getting-started/tutorial-ship/tests-1
