<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Authorization\PanelAbilities;
use Halogen\RelatedValues\Change;
use Halogen\RelatedValues\OffersOptions;
use Halogen\RelatedValues\Option;
use Halogen\RelatedValues\Options;
use Halogen\RelatedValues\RelatedValue;
use Halogen\RelatedValues\Save;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\Types\Type;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Spatie\Permission\Models\Permission;
use Spatie\Permission\Models\Role;
use Spatie\Permission\Support\Config;

/**
 * The abilities that a role grants, of those that the panel checks. An editor gives and takes only those that they hold. A
 * save keeps the others, and those that the panel no longer checks until someone who holds one takes it.
 *
 * @extends RelatedValue<Role, list<string>>
 *
 * @implements OffersOptions<Role>
 */
final class Abilities extends RelatedValue implements OffersOptions
{
    public function __construct(private readonly PanelAbilities $panel, private readonly Grants $grants, private readonly Roles $roles) {}

    public function cast(): string
    {
        return 'array';
    }

    public function schema(JsonSchema $schema): Type
    {
        return $schema->array()->items($schema->string());
    }

    public function load(Collection $records): iterable
    {
        return $this->roles->query()->whereKey($records->modelKeys())->with('permissions')->get()
            ->mapWithKeys(fn (Role $role): array => [Roles::keyOf($role) => self::names($role)]);
    }

    public function save(Model $record, mixed $value, Save $save): ?Change
    {
        $held = $this->grants->of(Auth::user());
        $record->unsetRelation('permissions');
        $stored = self::names($record);
        $given = array_values(array_diff($value, $stored));
        $taken = array_values(array_filter(array_diff($stored, $value), $held->has(...)));
        if (! array_all($given, $held->has(...))) {
            throw new AuthorizationException;
        }
        if ($given === [] && $taken === []) {
            return null;
        }
        if ($given !== []) {
            /** @var class-string<Permission> $permission */
            $permission = Config::permissionModel();
            $record->givePermissionTo(array_map(fn (string $name): Model => $permission::query()->firstOrCreate(['name' => $name, 'guard_name' => $this->roles->guard()]), $given));
        }
        if ($taken !== []) {
            $record->revokePermissionTo($record->permissions->whereIn('name', $taken)->all());
        }

        return new Change($stored, self::names($record->unsetRelation('permissions')));
    }

    public function options(?Model $record): Options
    {
        $held = $this->grants->of(Auth::user());
        $listed = $groups = [];
        foreach ($this->panel->all() as $one) {
            $name = $one->ability->name;
            if (! isset($listed[$name])) {
                $listed[$name] = true;
                $groups["{$one->subject->name} {$one->slug}"] ??= [$one->label, []];
                $groups["{$one->subject->name} {$one->slug}"][1][] = self::option($name, $held);
            }
        }
        $stale = array_filter($record === null ? [] : self::names($record), fn (string $name): bool => ! isset($listed[$name]));
        if ($stale !== []) {
            $groups[] = [__('No longer checked'), array_map(fn (string $name): Option => self::option($name, $held), $stale)];
        }
        $options = Options::make();
        foreach ($groups as [$label, $offered]) {
            $options->group($label, $offered);
        }

        return $options;
    }

    private static function option(string $name, Held $held): Option
    {
        $option = Option::make($name, self::label($name))->description($name);

        return $held->has($name) ? $option : $option->disabled();
    }

    /** The usual methods of a policy have a word of their own, and any other is its name in words. */
    private static function label(string $name): string
    {
        $method = Str::after($name, '::');

        return match ($method) {
            'view_any' => __('List'),
            'view' => __('View'),
            'create' => __('Create'),
            'update' => __('Edit'),
            'delete' => __('Delete'),
            'restore' => __('Restore'),
            'force_delete' => __('Delete permanently'),
            'export' => __('Export'),
            'import' => __('Import'),
            'reorder' => __('Reorder'),
            'share_views' => __('Share views'),
            default => Str::ucfirst(str_replace('_', ' ', $method)),
        };
    }

    /** @return list<string> */
    private static function names(Role $role): array
    {
        return array_values($role->permissions->map(fn (Model $permission): string => $permission->getAttribute('name'))->sort()->all());
    }
}
