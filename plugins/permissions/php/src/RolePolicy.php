<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Authenticatable;
use Spatie\Permission\Models\Role;

/** Asks for the abilities itself, such as `RolePolicy::update`, since the application may check a role outside the panel. */
final readonly class RolePolicy
{
    public function __construct(private Roles $roles, private Grants $grants) {}

    public function viewAny(Authenticatable $user): bool
    {
        return $this->holds($user, 'view_any');
    }

    public function view(Authenticatable $user, Role $role): bool
    {
        return $this->holds($user, 'view');
    }

    public function create(Authenticatable $user): bool
    {
        return $this->holds($user, 'create');
    }

    public function update(Authenticatable $user, Role $role): Response
    {
        return $this->holds($user, 'update') ? $this->change($user, $role) : Response::deny();
    }

    public function delete(Authenticatable $user, Role $role): Response
    {
        $change = $this->change($user, $role);

        return match (true) {
            ! $this->holds($user, 'delete') => Response::deny(),
            $this->roles->isSuperAdmin($role) => Response::deny(__('The :role role can\'t be deleted.', ['role' => $role->name])),
            $change->denied() => $change,
            ! $this->grants->covers($user, $role) => Response::deny(__('You can\'t delete the :role role: you don\'t hold each of its abilities.', ['role' => $role->name])),
            default => $change,
        };
    }

    private function change(Authenticatable $user, Role $role): Response
    {
        return match (true) {
            $this->grants->of($user)->isSuperAdmin => Response::allow(),
            $this->roles->isSuperAdmin($role) => Response::deny(__('Only a super admin gives or changes the :role role.', ['role' => $role->name])),
            $this->roles->isShared($role) => Response::deny(__('This role is the whole application\'s, which only a super admin changes.')),
            default => Response::allow(),
        };
    }

    private function holds(Authenticatable $user, string $method): bool
    {
        return $this->grants->of($user)->has("RolePolicy::{$method}");
    }
}
