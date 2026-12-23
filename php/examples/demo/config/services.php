<?php

declare(strict_types=1);

return [
    // On a public deployment, the command that puts the data back to the seed.
    'demo' => [
        'reset_command' => env('DEMO_RESET_COMMAND'),
    ],
    // The login page shows "Continue with GitHub" once both are set.
    'github' => [
        'client_id' => env('GITHUB_CLIENT_ID'),
        'client_secret' => env('GITHUB_CLIENT_SECRET'),
        'redirect' => null,
    ],
    'partner_feed' => [
        'url' => env('PARTNER_FEED_URL', 'https://partners.theforge.example/feed.json'),
    ],
];
