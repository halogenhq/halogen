<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Action\Definition;
use Halogen\Action\UrlAction;
use Halogen\CustomPage;
use Halogen\Schema\Width;
use Illuminate\Http\Request;

final class CalendarPage extends CustomPage
{
    public function ability(): string
    {
        return 'open-settings';
    }

    public function component(): string
    {
        return 'Calendar';
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function headerActions(): array
    {
        return [PurgeCache::class, PurgeCache::using(fn (Definition $action): Definition => $action->name('cache-report')->downloads()), UrlAction::make('Help')->url('https://example.com/help')->visibleFor('change-settings')->openUrlInNewTab()];
    }

    public function props(Request $request): array
    {
        return ['month' => $request->string('month', '2026-12')->value()];
    }

    public function handlers(): array
    {
        return ['move-event' => MoveEvent::class];
    }
}
