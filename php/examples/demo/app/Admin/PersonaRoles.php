<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\Role as Persona;
use App\Models\Publication;
use App\Models\User;
use Closure;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\DB;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;

/**
 * The Permissions plugin's roles. Each member of the staff holds the one of their persona in every title, and the
 * editor-in-chief narrows it on the Roles page. The policies still read the persona, so a role only narrows what they allow.
 */
final readonly class PersonaRoles
{
    /** The plugin's super admin, who holds every ability and still meets the policies. */
    public const string EDITOR_IN_CHIEF = 'editor-in-chief';

    // The Roles page's and the Roles actions', which the editor-in-chief alone holds.
    private const array PLUGIN_OWNERS = ['RolePolicy', 'AssignRoles', 'AssignRolesInBulk'];

    public function __construct(private CurrentTenant $tenants, private PanelAbilities $abilities) {}

    /** Gives a member their persona's role in every title, in place of the previous persona's. A role given on the Staff page stays. */
    public function follow(User $member, ?Persona $previous = null): void
    {
        foreach (Publication::query()->get() as $title) {
            $this->in($title, function () use ($member, $previous): void {
                if ($previous !== null) {
                    $member->removeRole($this->of($previous));
                }
                $member->assignRole($this->of($member->role));
            });
        }
    }

    public function appointEditorInChief(User $member): void
    {
        foreach (Publication::query()->get() as $title) {
            $this->in($title, fn (): User => $member->assignRole($this->shared(self::EDITOR_IN_CHIEF)));
        }
    }

    /** Gives the staff their roles in a title that opens, and the editor-in-chief's to whoever has it in another. */
    public function open(Publication $title): void
    {
        $this->in($title, function (): void {
            foreach (User::query()->get() as $member) {
                $member->assignRole($this->of($member->role));
            }
            $chief = $this->shared(self::EDITOR_IN_CHIEF);
            $holders = DB::table('model_has_roles')->where('role_id', $chief->getKey())->distinct()->pluck('model_id');
            foreach (User::query()->whereKey($holders)->get() as $member) {
                $member->assignRole($chief);
            }
        });
    }

    /** The publisher's role of a persona. It starts with every ability that the panel checks but the plugin's own. */
    public function of(Persona $persona): Role
    {
        $role = $this->shared($persona->value);
        if ($role->wasRecentlyCreated) {
            $role->syncPermissions($this->permissions());
        }

        return $role;
    }

    private function shared(string $name): Role
    {
        return Role::query()->firstOrCreate(['name' => $name, 'guard_name' => 'web', 'team_id' => null]);
    }

    /** @return Collection<int, Permission> */
    private function permissions(): Collection
    {
        return collect($this->abilities->all())
            ->reject(fn (PanelAbility $listed): bool => in_array($listed->ability->owner, self::PLUGIN_OWNERS, true))
            ->map(fn (PanelAbility $listed): string => $listed->ability->name)
            ->unique()
            ->map(fn (string $name): Permission => Permission::query()->firstOrCreate(['name' => $name, 'guard_name' => 'web']))
            ->values();
    }

    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @return TResult
     */
    private function in(Publication $title, Closure $run): mixed
    {
        return $this->tenants->run('admin', $title, $run);
    }
}
