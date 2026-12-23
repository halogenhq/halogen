<?php

declare(strict_types=1);

return [
    // The model of the website's posts, and the column whose value ends a post's link.
    'post_model' => null,
    'slug' => 'slug',

    // Where the website serves a post, before its slug.
    'post_path' => env('REDIRECTS_POST_PATH', '/posts/'),

    // The property whose crawl errors list the links that readers no longer reach.
    'search_console_property' => env('REDIRECTS_SEARCH_CONSOLE_PROPERTY', 'https://theforge.example/'),
];
