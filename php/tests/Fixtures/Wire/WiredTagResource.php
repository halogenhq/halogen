<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Newsroom\TagResource;

/** The tags, which AI clients don't reach. */
final class WiredTagResource extends TagResource
{
    public function ai(Columns $tag): AiAccess
    {
        return AiAccess::none();
    }
}
