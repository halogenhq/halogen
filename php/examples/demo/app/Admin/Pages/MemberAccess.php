<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use Halogen\Action\Input;

/** What a staff member's role lets them do in the panel. */
final readonly class MemberAccess implements Input
{
    /** @param array<string, string> $abilities Each check of the panel's, as `posts · PostPolicy::create`, and what the role gets. */
    public function __construct(public array $abilities) {}
}
