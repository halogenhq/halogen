<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Enums\Stage;
use App\Models\Category;
use App\Models\Post;
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Laravel\Pennant\Feature;

final class PostPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Post $post): bool
    {
        // The View page shows a licensed cover, which a freelancer may not use.
        return $user->role !== Role::Contributor;
    }

    public function create(User $user): Response
    {
        return $user->role->canEdit() || $user->role->isWriter()
            ? Response::allow()
            : Response::deny(__("You don't write posts"));
    }

    public function update(User $user, Post $post): Response
    {
        return $this->writes($user, $post)
            ? Response::allow()
            : Response::deny(__('You can only edit your own posts'));
    }

    /** Whoever holds the link reads the draft, so the editor-in-chief opens it to the writers one at a time. */
    public function sharePreview(User $user, Post $post): Response
    {
        $answer = $this->update($user, $post);

        return $answer->denied() || Feature::for($user)->active('shared_previews')
            ? $answer
            : Response::deny(__("The editor-in-chief hasn't opened shared previews to you"));
    }

    public function delete(User $user, Post $post): Response
    {
        return match (true) {
            $post->published => Response::deny(__('Unpublish the post before deleting it')),
            $this->writes($user, $post) => Response::allow(),
            default => Response::deny(__('You can only delete your own posts')),
        };
    }

    public function publishPosts(User $user): Response
    {
        return match ($user->role) {
            Role::Admin, Role::Editor, Role::Author => Response::allow(),
            Role::Contributor => Response::deny(__('An editor publishes your posts')),
            default => Response::deny(__('You can only publish your own posts')),
        };
    }

    public function publish(User $user, Post $post): Response
    {
        $answer = $this->publishPosts($user);

        return $answer->denied() || $user->role->canEdit() || $post->user_id === $user->id
            ? $answer
            : Response::deny(__('You can only publish your own posts'));
    }

    /** A writer sends a draft, and nothing that the editors already have. */
    public function submitForReview(User $user, Post $post): Response
    {
        return match ($post->stage) {
            Stage::Draft => $this->update($user, $post),
            Stage::InReview => Response::deny(__('The post is already in review')),
            Stage::Pitch => Response::deny(__('An editor commissions a pitch before it\'s written')),
            Stage::Ready => Response::deny(__('The post is already reviewed')),
        };
    }

    /** The board reads the review thread, and writes in it no more than in the post. */
    public function discuss(User $user, Post $post): Response
    {
        return $this->writes($user, $post) ? Response::allow() : Response::deny(__("The post's writer and the editors discuss it"));
    }

    public function changeAuthor(User $user, Post $post): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('An editor hands posts over'));
    }

    public function syncPartnerFeed(User $user): Response
    {
        return $user->role->canEdit() ? Response::allow() : Response::deny(__('An editor syncs the partner feed'));
    }

    public function feature(User $user): bool
    {
        return $user->role->canEdit();
    }

    public function assignReviewer(User $user): Response
    {
        return $user->role->canEdit()
            ? Response::allow()
            : Response::deny(__('An editor chooses the reviewer'));
    }

    /** A contributor lists no section, so an editor files their posts. */
    public function filePosts(User $user): Response
    {
        return Gate::forUser($user)->inspect('viewAny', Category::class);
    }

    /** A moderator lists no staff, so the review desk's filter offers them no reviewer. */
    public function seeReviewers(User $user): Response
    {
        return Gate::forUser($user)->inspect('viewAny', User::class);
    }

    /** A board member only reads the posts. */
    public function readOnly(User $user): bool
    {
        return $user->role === Role::Viewer;
    }

    public function shareViews(User $user): bool
    {
        return $user->role->canEdit();
    }

    public function viewFee(User $user): bool
    {
        return $user->isAdmin();
    }

    private function writes(User $user, Post $post): bool
    {
        return $user->role->canEdit() || ($user->role->isWriter() && $post->user_id === $user->id);
    }
}
