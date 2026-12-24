<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Gazette;

use Halogen\Tests\Fixtures\Newsroom\IssueResource;

final class GazetteIssueResource extends IssueResource
{
    public function relationManagers(): array
    {
        return [IssueExtras::class];
    }

    public function recordSubNavigation(): array
    {
        return [];
    }
}
