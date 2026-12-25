<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who sees the backups, who makes and deletes them, and who downloads one, as the application's gate answers. */
final readonly class BackupPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewBackups');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function backUp(Authenticatable $user): Response
    {
        return $this->also($user, 'manageBackups');
    }

    public function delete(Authenticatable $user, Archive $archive): Response
    {
        $answer = $this->also($user, 'manageBackups');

        return $answer->allowed() && $archive->is_newest ? Response::deny(__('It is the newest archive of its destination.')) : $answer;
    }

    public function download(Authenticatable $user): Response
    {
        return $this->also($user, 'downloadBackups');
    }

    /** The ability of those who see the backups. */
    private function also(Authenticatable $user, string $ability): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect($ability) : $sees;
    }
}
