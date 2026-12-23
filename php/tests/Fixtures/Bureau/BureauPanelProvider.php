<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Bureau;

use Halogen\Discussions\DiscussionReason;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Newsroom\Publication;

final class BureauPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('bureau')->renderer(PlainRenderer::class)->accessFor('open-admin')->tenant(Publication::class)
            ->resources([DispatchResource::class])->pages([WirePage::class])
            ->databaseNotifications()->broadcasting()
            ->discussions('name', 'email')->discussionMail(DiscussionReason::Mention)
            ->collaborationDrafts()->collaborationDraftRetention(7);
    }
}
