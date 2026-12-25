<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\ActionChange;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;
use Halogen\Table\SelectFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use Spatie\Permission\Models\Role;
use Spatie\Permission\PermissionRegistrar;
use Spatie\Permission\Support\Config;

/** What the plugin adds to the resource of the panel's users. */
final readonly class Assignments
{
    private const int MOST_FOUND = 50;

    public function __construct(private Roles $roles, private Grants $grants) {}

    /**
     * @template TAction of Definition<*, RolesInput>
     *
     * @param  TAction  $action
     * @return TAction
     */
    public function define(Definition $action): Definition
    {
        return $action->label(__('Roles'))->icon(Icon::ShieldCheck)
            ->modalHeading(__('Roles'))
            ->modalDescription(__('You give a role only when you hold each of its abilities.'))
            ->schema(RolesInput::class, fn (Columns $input): array => [
                Select::make($input->give)->label(__('Give'))->multiple()->searchResultsUsing($this->search(...))->optionLabelsUsing($this->labels(...)),
                Select::make($input->take)->label(__('Take away'))->multiple()->searchResultsUsing($this->search(...))->optionLabelsUsing($this->labels(...)),
            ]);
    }

    public function column(): TextColumn
    {
        return TextColumn::loaded('roles', fn (Collection $users): iterable => $users->map(fn (Model $user): Model => $user->withoutRelations())
            ->load(['roles' => fn (mixed $of) => $of->where(Config::rolesTable().'.guard_name', $this->roles->guard())])
            ->mapWithKeys(fn (Model $user): array => [Roles::keyOf($user) => $user->getRelation('roles')->pluck('name')->sort()->implode(', ')]))
            ->label(__('Roles'));
    }

    public function filter(): SelectFilter
    {
        return SelectFilter::query('roles')->label(__('Roles'))->multiple()->searchable()
            ->searchResultsUsing($this->search(...))->optionLabelsUsing($this->labels(...))
            ->queryUsing(fn (Builder $users, array $roles): Builder => $users->whereHas('roles', fn (Builder $of): Builder => $of->where(Config::rolesTable().'.guard_name', $this->roles->guard())->whereKey($roles)));
    }

    /**
     * Gives the user roles and takes others, as the one who acts may. A role in both is given.
     *
     * @throws ValidationException
     */
    public function assign(Model $user, RolesInput $input): ?ActionChange
    {
        /** @var Collection<string, Role> $reached */
        $reached = $this->roles->query()->get()->keyBy(Roles::keyOf(...));
        foreach (['give' => $input->give, 'take' => $input->take] as $field => $keys) {
            foreach ($keys as $key) {
                $this->authorize($field, $reached->get($key));
            }
        }
        $held = $this->roles->of($user)->get();
        $give = $reached->only($input->give)->diff($held);
        $take = $held->only($input->take)->except($input->give);
        if ($give->isEmpty() && $take->isEmpty()) {
            return null;
        }
        foreach ($take as $role) {
            if ($this->roles->isSuperAdmin($role) && $this->isLastHolder($role)) {
                throw ValidationException::withMessages(['take' => __('The :role role keeps its last holder.', ['role' => $role->name])]);
            }
        }
        $holder = $user->withoutRelations();
        if ($give->isNotEmpty()) {
            $holder->assignRole($give->values()->all()); // @phpstan-ignore method.notFound (Of HasRoles, which the plugin checks at boot.)
        }
        if ($take->isNotEmpty()) {
            $holder->removeRole($take->values()->all()); // @phpstan-ignore method.notFound (Of HasRoles too.)
        }
        $user->unsetRelation('roles');

        return ActionChange::make('roles', __('Roles'), self::names($held), self::names($this->roles->of($user)->get()));
    }

    private function authorize(string $field, ?Role $role): void
    {
        $editor = Auth::user();
        $refusal = match (true) {
            $role === null => __('The role isn\'t one of this panel\'s.'),
            $this->grants->of($editor)->isSuperAdmin => null,
            $this->roles->isSuperAdmin($role) => __('Only a super admin gives or changes the :role role.', ['role' => $role->name]),
            ! $this->grants->covers($editor, $role) => __('You can\'t give the :role role: you don\'t hold each of its abilities.', ['role' => $role->name]),
            default => null,
        };
        if ($refusal !== null) {
            throw ValidationException::withMessages([$field => $refusal]);
        }
    }

    /** Locks the role, so that two runs at once can't each take it from one of its last two holders. */
    private function isLastHolder(Role $role): bool
    {
        $this->roles->query()->whereKey($role->getKey())->lockForUpdate()->first();

        $holders = $this->roles->holders()->where(app(PermissionRegistrar::class)->pivotRole, $role->getKey())->lockForUpdate()->limit(2)->pluck(Config::morphKey());

        return ! $holders->has(1);
    }

    /** @return array<string> The names, by the role's key. */
    private function search(string $text): array
    {
        return array_slice(array_filter($this->offered(), fn (string $name): bool => $text === '' || Str::contains($name, $text, ignoreCase: true)), 0, self::MOST_FOUND, preserve_keys: true);
    }

    /**
     * @param  list<string>  $keys
     * @return array<string>
     */
    private function labels(array $keys): array
    {
        return array_intersect_key($this->offered(), array_flip($keys));
    }

    /** @return array<string> */
    private function offered(): array
    {
        return $this->roles->query()->orderBy('name')->get()->mapWithKeys(fn (Role $role): array => [Roles::keyOf($role) => $role->name])->all();
    }

    /**
     * @param  Collection<int, Role>  $roles
     * @return list<string>
     */
    private static function names(Collection $roles): array
    {
        return array_values($roles->map(fn (Role $role): string => $role->name)->sort()->all());
    }
}
