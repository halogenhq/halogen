<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\MediaFile;
use App\Models\User;
use Illuminate\Auth\Access\Response;

/** The editors keep the images of the articles, and the board browses them. Writers attach theirs to their own articles. */
final class MediaFilePolicy
{
    public function viewAny(User $user): Response
    {
        return $user->role === Role::Viewer ? Response::allow() : $this->keeps($user);
    }

    public function create(User $user): Response
    {
        return Response::deny(__('Attach an image to an article from its editor.'));
    }

    public function update(User $user, MediaFile $image): Response
    {
        return $this->keeps($user);
    }

    public function delete(User $user, MediaFile $image): Response
    {
        $keeps = $this->keeps($user);

        return $keeps->allowed() && $image->isShown()
            ? Response::deny(__('An article shows this image: take it out of the article first.'))
            : $keeps;
    }

    private function keeps(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__("The editors keep the articles' images."));
    }
}
