<?php

declare(strict_types=1);

// #region test-and-deploy/test-actions/accounts-2
use function Pest\Laravel\get;

it('sends a guest to the login page', function () {
    get('/admin/orders')->assertRedirect('/admin/login');
});
// #endregion test-and-deploy/test-actions/accounts-2
