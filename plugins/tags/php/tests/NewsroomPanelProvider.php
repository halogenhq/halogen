<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Tags\TagsPlugin;

/** A panel whose publications keep their own topics and share the languages. */
final class NewsroomPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('newsroom')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->tenant(Publication::class)
            ->databaseNotifications()
            ->resources([MeetupResource::class, TopicResource::class])
            ->plugins([TagsPlugin::make()->sharedTypes('language')]);
    }
}
