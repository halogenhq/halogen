<?php

declare(strict_types=1);

use Tests\TestCase;

it('brings what the Tags plugin boots with', function () {
    TestCase::assertPluginConforms('tags');
});
