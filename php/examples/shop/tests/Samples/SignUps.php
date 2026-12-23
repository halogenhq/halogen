<?php

declare(strict_types=1);

namespace Tests\Samples;

use Docs\Users\Snippets;
use Tests\ServesPanel;

/** The panel of the page on registration. */
final class SignUps
{
    public static function serve(): void
    {
        ServesPanel::serve(Snippets::registration());
    }
}
