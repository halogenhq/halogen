<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\IssueStatus;
use App\Models\Issue;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class IssuePolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->edits($user);
    }

    public function update(User $user, Issue $issue): Response
    {
        return $this->edits($user);
    }

    public function delete(User $user, Issue $issue): Response
    {
        return $this->edits($user);
    }

    public function sendTest(User $user, Issue $issue): Response
    {
        return $this->edits($user);
    }

    public function send(User $user, Issue $issue): Response
    {
        return $issue->status === IssueStatus::Sent ? Response::deny(__('The issue is already sent.')) : $this->edits($user);
    }

    private function edits(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__('The editors write the newsletter.'));
    }
}
