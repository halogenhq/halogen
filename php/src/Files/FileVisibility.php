<?php

declare(strict_types=1);

namespace Halogen\Files;

/** Whether anyone with a file's URL reads it, or only whoever the panel signs one for. */
enum FileVisibility: string
{
    case Public = 'public';
    case Private = 'private';
}
