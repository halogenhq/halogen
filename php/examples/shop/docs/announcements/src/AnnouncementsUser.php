<?php

declare(strict_types=1);

namespace Acme\Announcements;

// #region extending/publish-a-plugin/7
use Illuminate\Contracts\Auth\Authenticatable;

/** What the announcements need from the application's user. */
interface AnnouncementsUser extends Authenticatable
{
    /** Whether the user may publish announcements to the staff. */
    public function canPublishAnnouncements(): bool;
}
// #endregion extending/publish-a-plugin/7
