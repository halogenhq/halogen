<?php

declare(strict_types=1);

namespace App\Policies;

use App\Enums\Role;
use App\Models\Post;
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;

final class UserPolicy
{
    public function viewAny(User $user): Response
    {
        return $user->role !== Role::Moderator
            ? Response::allow()
            : Response::deny(__('Moderators have no staff list.'));
    }

    public function view(User $user, User $member): bool
    {
        return $user->role !== Role::Moderator;
    }

    public function create(User $user): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, User $member): Response
    {
        return match (true) {
            $user->isAdmin() => Response::allow(),
            $user->role === Role::Editor && ! $member->isAdmin() => Response::allow(),
            $user->role === Role::Editor => Response::deny(__('Only admins edit another admin.')),
            $user->role->isWriter() && $member->is($user) => Response::allow(),
            default => Response::deny(__("You can't edit staff.")),
        };
    }

    public function delete(User $user, User $member): Response
    {
        return match (true) {
            $member->is($user) => Response::deny(__("You can't delete yourself.")),
            $user->isAdmin() => Response::allow(),
            default => Response::deny(__('Only admins delete staff.')),
        };
    }

    public function resetMultiFactorAuthentication(User $user, User $member): Response
    {
        return match (true) {
            $member->is($user) => Response::deny(__('Manage your own on your profile.')),
            $user->isAdmin() => Response::allow(),
            default => Response::deny(__('Only admins reset multi-factor authentication.')),
        };
    }

    public function viewFees(User $user): bool
    {
        return Gate::forUser($user)->allows('viewFee', Post::class);
    }

    public function downloadFeeStatement(User $user, User $member): Response
    {
        return $this->viewFees($user) ? Response::allow() : Response::deny(__('Only admins see what the magazine pays.'));
    }

    public function changeRole(User $user, User $member): bool
    {
        return $user->isAdmin() && ! $member->is($user);
    }

    public function revokeAiAccess(User $user, User $member): Response
    {
        return match (true) {
            $member->is($user) => Response::deny(__('Manage your own on your profile.')),
            $user->isAdmin() => Response::allow(),
            default => Response::deny(__("Only admins revoke a colleague's AI access.")),
        };
    }

    /** The tokens of the magazine's own API, such as a departing writer's. */
    public function manageApiTokens(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny(__('Only admins manage API tokens.'));
    }

    /** What a role gives a colleague, which an admin reads before changing it. */
    public function viewAccess(User $user, User $member): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny(__('Only admins see what a role may do.'));
    }

    public function assignRole(User $user): bool
    {
        return $user->isAdmin();
    }
}
