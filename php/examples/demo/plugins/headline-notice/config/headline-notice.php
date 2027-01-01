<?php

declare(strict_types=1);

return [
    // Where the website serves a post, before its slug.
    'post_path' => env('HEADLINE_NOTICE_POST_PATH', '/read/'),

    // The property whose crawl errors list the links that readers no longer reach.
    'search_console_property' => env('HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY', 'https://theforge.example/'),
];
