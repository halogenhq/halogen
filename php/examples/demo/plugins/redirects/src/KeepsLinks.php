<?php

declare(strict_types=1);

namespace Halogen\Redirects;

/** What the plugin asks of the application's user. */
interface KeepsLinks
{
    /** Whether the user adds, changes and removes redirects. */
    public function canKeepLinks(): bool;

    /** Whether the user reads the redirects and checks where a link leads. */
    public function canReadLinks(): bool;
}
