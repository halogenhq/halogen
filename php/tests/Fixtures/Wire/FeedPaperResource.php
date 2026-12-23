<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Archive\PaperResource;

final class FeedPaperResource extends PaperResource
{
    public function api(Columns $paper): ApiAccess
    {
        return ApiAccess::read()->create();
    }

    public function ai(Columns $paper): AiAccess
    {
        return AiAccess::read();
    }
}
