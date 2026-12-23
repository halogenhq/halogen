<?php

declare(strict_types=1);

namespace Docs\Collaboration;

use Halogen\Discussions\DiscussionReason;
use Halogen\Panel;
use Halogen\React\React;

final class Snippets
{
    public static function drafts(): Panel
    {
        // #region panels/collaboration/2
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->broadcasting()
            ->collaborationDrafts();
        // #endregion panels/collaboration/2
    }

    public static function retention(): Panel
    {
        // #region panels/collaboration/4
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->broadcasting()
            ->collaborationDrafts()
            ->collaborationDraftRetention(7);
        // #endregion panels/collaboration/4
    }

    public static function discussions(): Panel
    {
        // #region panels/collaboration/discussions-1
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->discussions()
            ->broadcasting();
        // #endregion panels/collaboration/discussions-1
    }

    public static function search(): Panel
    {
        // #region panels/collaboration/mention-search
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->discussions('name', 'email');
        // #endregion panels/collaboration/mention-search
    }

    public static function mail(): Panel
    {
        // #region panels/collaboration/discussions-6
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->discussions()
            ->discussionMail(DiscussionReason::Mention);
        // #endregion panels/collaboration/discussions-6
    }
}
