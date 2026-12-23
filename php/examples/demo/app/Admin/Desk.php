<?php

declare(strict_types=1);

namespace App\Admin;

/** The magazine's desks, which group the panel's sidebar. */
enum Desk: string
{
    case Newsroom = 'Newsroom';
    case Events = 'Events';
    case Audience = 'Audience';
    case Administration = 'Administration';
}
