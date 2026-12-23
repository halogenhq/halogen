<?php

declare(strict_types=1);

namespace Acme\Announcements\Tests;

// #region test-and-deploy/test-extensions/tests-own-user
use Acme\Announcements\AnnouncementsUser;
use Illuminate\Foundation\Auth\User;

/**
 * @property int $id
 * @property bool $edits
 */
class Colleague extends User implements AnnouncementsUser
{
    protected $guarded = [];

    public function canPublishAnnouncements(): bool
    {
        return $this->edits;
    }
}
// #endregion test-and-deploy/test-extensions/tests-own-user
