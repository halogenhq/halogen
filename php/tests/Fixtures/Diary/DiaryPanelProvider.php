<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

/** The workshop's diary, whose last save wins. */
final class DiaryPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('diary')->renderer(PlainRenderer::class)->accessFor('open-admin')->accessTokens()->api(Api::make())
            ->resources([RepairResource::class])->pages([Diary::class]);
    }
}
