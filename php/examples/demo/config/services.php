<?php

declare(strict_types=1);

return [
    // The provider of `config/ai.php` that answers the newsroom's assistant in place of its script.
    'assistant' => [
        'provider' => env('AI_PROVIDER'),
    ],
    // A public deployment's alone.
    'demo' => [
        // What draws the panels, react, vue or svelte.
        'renderer' => env('FORGE_RENDERER', 'react'),
        // The command that puts the data back to the seed.
        'reset_command' => env('DEMO_RESET_COMMAND'),
        // The account that the login page starts with, which its visitors share.
        'login_email' => env('DEMO_LOGIN_EMAIL'),
        'login_password' => env('DEMO_LOGIN_PASSWORD'),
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
