<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class AdminPolicy
{
    public function viewPanel(User $user): bool
    {
        return true;
    }

    /** Admins and editors publish, change the settings and keep the staff, so a leaked password alone never gets in as one. */
    public function requiresMultiFactorAuthentication(User $user): bool
    {
        return $user->role->canEdit();
    }

    /** An admin closes a staff account, and a freelance writer deletes theirs in the portal. */
    public function deleteOwnAccount(User $user): Response
    {
        return Response::deny($user->role === Role::Contributor
            ? __("A freelance writer deletes their account in the writers' portal")
            : __('An admin closes a staff account from the Staff list'));
    }

    /** Launching a title, and its profile. */
    public function managePublications(User $user): Response
    {
        return $user->role === Role::Admin ? Response::allow() : Response::deny(__("The publisher's admins look after its titles"));
    }

    public function viewAnalytics(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('Only editors read the analytics'));
    }

    /** The editor-in-chief and the board review the newsroom's changes. */
    public function viewActivity(User $user): bool
    {
        return $user->role === Role::Admin || $user->role === Role::Viewer;
    }

    /** The log as a file leaves the newsroom, which the editor-in-chief alone decides. */
    public function exportActivity(User $user): bool
    {
        return $user->role === Role::Admin;
    }

    /** The house style, which writers and their editors follow. */
    public function viewStyleGuide(User $user): bool
    {
        return $user->role === Role::Editor || $user->role === Role::Author || $user->role === Role::Contributor;
    }

    public function viewSettings(User $user): Response
    {
        return $user->role->canEdit() || $user->role === Role::Viewer || $user->role === Role::Author
            ? Response::allow()
            : Response::deny(__("The editors keep the publication's settings"));
    }

    public function updateSettings(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('Only editors change the settings'));
    }

    /** The editors and the admins share a saved screen with the newsroom. */
    public function shareScreens(User $user): bool
    {
        return $user->role->canEdit();
    }

    public function inviteStaff(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny(__('Only admins invite staff'));
    }

    /** The admins answer for the website's host and the magazine's data. */
    public function keepsTheHost(User $user): bool
    {
        return $user->isAdmin();
    }

    /** The editors, who send the issues, watch them go out. */
    public function viewOperations(User $user): bool
    {
        return $user->role->canEdit();
    }

    /** The editors deal with the syndication partners, and read which readers' mail came back. */
    public function keepsTheWebhooks(User $user): bool
    {
        return $user->role->canEdit();
    }

    /** The editors see who has what. The editor-in-chief changes it. */
    public function viewFeatureFlags(User $user): bool
    {
        return $user->role->canEdit();
    }

    public function manageFeatureFlags(User $user): bool
    {
        return $user->isAdmin();
    }

    /** The community team, who keep the subscribers, word the emails they get. */
    public function wordsEmails(User $user): bool
    {
        return $user->role->canModerate();
    }

    public function viewRedirects(User $user): bool
    {
        return $user->role->canEdit() || $user->role === Role::Viewer;
    }

    public function manageRedirects(User $user): bool
    {
        return $user->role->canEdit();
    }

    public function clearDrafts(User $user): Response
    {
        return $user->role->isWriter() ? Response::allow() : Response::deny(__('Only writers keep drafts here'));
    }
}
