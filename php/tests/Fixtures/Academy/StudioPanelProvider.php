<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class StudioPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('studio')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')->activityLog()
            ->resources([AccompaniedCourseResource::class, LessonResource::class, RecordingResource::class]);
    }
}
