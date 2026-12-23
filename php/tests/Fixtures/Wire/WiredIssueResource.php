<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Tests\Fixtures\Newsroom\IssueResource;

final class WiredIssueResource extends IssueResource
{
    public function api(Columns $issue): ApiAccess
    {
        return ApiAccess::read()->update();
    }

    public function ai(Columns $issue): AiAccess
    {
        return AiAccess::read()->update();
    }
}
