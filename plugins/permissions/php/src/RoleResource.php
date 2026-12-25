<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder as Query;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use Spatie\Permission\Exceptions\RoleAlreadyExists;
use Spatie\Permission\Models\Role;
use Spatie\Permission\PermissionRegistrar;

/** @extends \Halogen\Resource<Role> */
final class RoleResource extends Resource
{
    // More than any panel checks, so that the limit on a list's items never cuts a role short.
    private const int MAX_ABILITIES = 10_000;

    public function __construct(private readonly Permissions $plugin, private readonly Roles $roles, private readonly Abilities $abilities)
    {
        $this->model = Roles::model();
    }

    public function slug(): string
    {
        return 'roles';
    }

    public function modelLabel(): string
    {
        return __('role');
    }

    public function pluralModelLabel(): string
    {
        return __('roles');
    }

    public function navigationLabel(): string
    {
        return __('Roles');
    }

    public function navigationIcon(): Icon
    {
        return Icon::ShieldCheck;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    /** `query()` keeps a tenant's roles and the application's. */
    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function query(Builder $query): Builder
    {
        return $this->roles->reached($query);
    }

    public function recordTitle(Columns $role): Column
    {
        return $role->name;
    }

    public function form(Columns $role): Form
    {
        return Form::make([
            TextInput::make($role->name)->label(__('Name'))->required()->maxLength(191)
                ->uniqueWhere(fn (Query $query): Query => $this->roles->reached($query)),
            CheckboxList::related($role->input('abilities'), $this->abilities)->label(__('Abilities'))
                ->hint(__('What the policies may allow, not what they will'))
                ->searchable()->bulkToggleable()->columns(2)->maxItemsForProcessing(self::MAX_ABILITIES),
        ]);
    }

    public function table(Columns $role): Table
    {
        return Table::make([
            TextColumn::make($role->name)->label(__('Name'))->searchable()->sortable()
                ->descriptionUsing(fn (Role $role): ?string => $this->roles->isShared($role) ? trans()->string('Whole application') : null),
            TextColumn::loaded('abilities', fn (Collection $roles): iterable => $this->roles->query()->whereKey($roles->modelKeys())->withCount('permissions')->pluck('permissions_count', (new $this->model)->getKeyName()))
                ->label(__('Abilities')),
            TextColumn::loaded('users', $this->holders(...))->label(__('Users')),
        ])->defaultSort($role->name)->recordActions([EditAction::make(), DeleteAction::make()]);
    }

    public function createRecord(Model $record): Model
    {
        try {
            /** @var Role $role */
            $role = $this->model::create(['name' => $record->name, 'guard_name' => $this->roles->guard()]);
        } catch (RoleAlreadyExists|UniqueConstraintViolationException) {
            throw ValidationException::withMessages(['name' => __('Another role is named :name.', ['name' => $record->name])]);
        }
        // Eloquent drops a column that the table lacked as the process started, and a role without its team is every tenant's.
        if ($this->roles->isShared($role)) {
            throw new LogicException("The role [{$record->name}] was stored without its tenant. Restart the application's processes after the migration that adds the teams.");
        }

        return $role;
    }

    public function beforeCreate(Model $record): void
    {
        $this->refuseName($record->name);
        Roles::forgetCache();
    }

    public function beforeSave(Model $record): void
    {
        if ($record->isDirty('name')) {
            $stored = $record->newInstance([], true)->setRawAttributes($record->getRawOriginal(), true);
            if ($this->roles->isSuperAdmin($stored)) {
                throw ValidationException::withMessages(['name' => __('The :role role keeps its name.', ['role' => $stored->name])]);
            }
            $this->refuseName($record->name);
        }
        Roles::forgetCache();
    }

    public function beforeDelete(Model $record): void
    {
        Roles::forgetCache();
    }

    /** The super-admin role's name is its own, and one that a reader takes for it too. */
    private function refuseName(string $name): void
    {
        if (Str::lower(trim($name)) === Str::lower(trim($this->roles->superAdmin()))) {
            throw ValidationException::withMessages(['name' => __('Another role is named :name.', ['name' => $name])]);
        }
    }

    /**
     * @param  Collection<int, Role>  $roles
     * @return iterable<array-key, mixed>
     */
    private function holders(Collection $roles): iterable
    {
        $role = app(PermissionRegistrar::class)->pivotRole;
        $counts = $this->roles->holders()->whereIn($role, $roles->modelKeys())->groupBy($role)->selectRaw('count(*) as holders')->addSelect($role)->pluck('holders', $role);

        return $roles->mapWithKeys(fn (Role $one): array => [Roles::keyOf($one) => (int) $counts->get($one->getKey(), 0)]);
    }
}
