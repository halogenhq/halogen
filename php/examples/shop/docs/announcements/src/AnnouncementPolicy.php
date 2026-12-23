<?php

declare(strict_types=1);

namespace Acme\Announcements;

// #region extending/publish-a-plugin/7
final class AnnouncementPolicy
{
    public function viewAny(AnnouncementsUser $user): bool
    {
        return true;
    }

    public function create(AnnouncementsUser $user): bool
    {
        return $user->canPublishAnnouncements();
    }

    public function update(AnnouncementsUser $user, Announcement $announcement): bool
    {
        return $user->canPublishAnnouncements();
    }

    public function delete(AnnouncementsUser $user, Announcement $announcement): bool
    {
        return $user->canPublishAnnouncements();
    }
}
// #endregion extending/publish-a-plugin/7
