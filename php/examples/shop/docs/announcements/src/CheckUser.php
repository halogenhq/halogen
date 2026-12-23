<?php

declare(strict_types=1);

namespace Acme\Announcements;

// #region extending/publish-a-plugin/directory-check
use Illuminate\Foundation\Auth\User;

/** The user that the plugin directory's check logs in. */
final class CheckUser extends User implements AnnouncementsUser
{
    protected $attributes = ['id' => 1];

    public function canPublishAnnouncements(): bool
    {
        return true;
    }
}
// #endregion extending/publish-a-plugin/directory-check
