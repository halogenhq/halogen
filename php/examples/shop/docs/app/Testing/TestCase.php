<?php

namespace Docs\Testing;

// #region test-and-deploy/set-up-tests/3
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;

abstract class TestCase extends BaseTestCase
{
    use InteractsWithPanels, RefreshDatabase;

    protected bool $seed = true;
}
// #endregion test-and-deploy/set-up-tests/3
