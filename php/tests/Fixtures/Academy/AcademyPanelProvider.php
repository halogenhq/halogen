<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class AcademyPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('academy')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')->savedViews()->activityLog()->activityLogPageFor('open-admin')
            ->resources([CourseResource::class, LessonResource::class, ExerciseResource::class]);
    }
}
