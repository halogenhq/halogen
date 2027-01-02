<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Catalog;

use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\ExerciseResource;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

/** Pages whose URLs hold a value, the one with a fixed segment after the one that it goes before. */
final class CatalogPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('catalog')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)->filesDisk('local')->savedViews()->activityLog()->activityLogPageFor('open-admin')
            ->resources([CourseResource::class, LessonResource::class, ExerciseResource::class])
            ->pages([TermPage::class, EntryPage::class, ProposalPage::class, CatalogPage::class, YearPage::class, ArchivePage::class])
            ->assetModules([AssetModule::make('/build/studio/extensions.js')->pages(['Archive', 'Catalog', 'Entry', 'Proposal', 'Term', 'Year'])]);
    }
}
