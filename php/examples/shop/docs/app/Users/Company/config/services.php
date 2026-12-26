<?php

declare(strict_types=1);

// #region users-and-access/company-login/provider
return [
    'okta' => [
        'client_id' => env('OKTA_CLIENT_ID'),
        'client_secret' => env('OKTA_CLIENT_SECRET'),
        'base_url' => 'https://acme.okta.com',
        'redirect' => null,
    ],
];
// #endregion users-and-access/company-login/provider
