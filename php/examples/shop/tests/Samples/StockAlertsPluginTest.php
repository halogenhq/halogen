<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region test-and-deploy/test-extensions/1
use Tests\TestCase;

it('checks the Stock alerts plugin', function () {
    /** @var TestCase $this */
    $this->assertPluginConforms('stock-alerts', resource_path('js/halogen'));
});
// #endregion test-and-deploy/test-extensions/1
