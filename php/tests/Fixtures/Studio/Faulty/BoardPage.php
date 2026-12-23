<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio\Faulty;

use Halogen\CustomPage;
use Halogen\Tests\Fixtures\Studio\MoveEvent;

final class BoardPage extends CustomPage
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function component(): string
    {
        return 'Halogen/Dashboard';
    }

    public function handlers(): array
    {
        return ['actions' => MoveEvent::class, 'moveCard' => ReleaseData::class];
    }
}
