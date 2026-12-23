<?php

declare(strict_types=1);

namespace Tests\Samples;

use Docs\Users\Profile\Email\ProfilePage;
use Docs\Users\Snippets;
use Tests\ServesPanel;

/** The panel of the page on profiles, whose users change their address. */
final class Addresses
{
    public static function serve(): void
    {
        ServesPanel::serve(Snippets::emailChange()->profile(ProfilePage::class));
    }
}
