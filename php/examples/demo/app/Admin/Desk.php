<?php

declare(strict_types=1);

namespace App\Admin;

/** The magazine's desks, which group the panel's sidebar. */
enum Desk
{
    case Newsroom;
    case Events;
    case Audience;
    case Administration;
}
