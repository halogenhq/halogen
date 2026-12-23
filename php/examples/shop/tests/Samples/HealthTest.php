<?php

declare(strict_types=1);

// #region test-and-deploy/set-up-tests/smoke-tests-5
use Illuminate\Support\Facades\Artisan;

it('has the tables and the indexes that the panel asks for', function () {
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0, Artisan::output());
});
// #endregion test-and-deploy/set-up-tests/smoke-tests-5
