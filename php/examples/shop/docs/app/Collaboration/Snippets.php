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
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/2
            ->broadcasting()
            ->collaborationDrafts();
        // #endregion panels/collaboration/2
    }

    public static function retention(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/4
            ->broadcasting()
            ->collaborationDrafts()
            ->collaborationDraftRetention(7);
        // #endregion panels/collaboration/4
    }

    public static function discussions(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/discussions-1
            ->databaseNotifications()
            ->discussions()
            ->broadcasting();
        // #endregion panels/collaboration/discussions-1
    }

    public static function search(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/mention-search
            ->databaseNotifications()
            ->discussions('name', 'email');
        // #endregion panels/collaboration/mention-search
    }

    public static function mail(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/discussions-6
            ->databaseNotifications()
            ->discussions()
            ->discussionMail(DiscussionReason::Mention);
        // #endregion panels/collaboration/discussions-6
    }

    public static function mutes(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            // #region panels/collaboration/mutes-2
            ->databaseNotifications()
            ->discussions()
            ->discussionMail(DiscussionReason::Mention, DiscussionReason::Reply)
            ->discussionMutes();
        // #endregion panels/collaboration/mutes-2
    }
}
