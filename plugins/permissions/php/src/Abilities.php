<?php

declare(strict_types=1);

namespace Halogen\Permissions;

use Halogen\Authorization\AbilitySubject;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;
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
    private const array USUAL = [
        'view_any' => ['List', 'List :subject'],
        'view' => ['View', 'View :subject'],
        'create' => ['Create', 'Create :subject'],
        'update' => ['Edit', 'Edit :subject'],
        'delete' => ['Delete', 'Delete :subject'],
        'restore' => ['Restore', 'Restore :subject'],
        'force_delete' => ['Delete permanently', 'Delete :subject permanently'],
        'export' => ['Export', 'Export :subject'],
        'import' => ['Import', 'Import :subject'],
        'reorder' => ['Reorder', 'Reorder :subject'],
        'share_views' => ['Share views', 'Share views of :subject'],
    ];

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
        $listed = $groups = $owners = $subjects = [];
        $all = $this->panel->all();
        $under = fn (PanelAbility $one): string => "{$one->subject->name} {$one->slug}";
        // A resource's or a page's own policy decides the first of its abilities.
        foreach ($all as $one) {
            if ($one->subject !== AbilitySubject::Panel && ! isset($owners[$under($one)])) {
                [$owner, $method] = explode('::', $one->ability->name);
                $owners[$under($one)] = $owner;
                if (self::isUsual($method)) {
                    $subjects[$owner] ??= $one->label;
                }
            }
        }
        foreach ($all as $one) {
            $name = $one->ability->name;
            if (! isset($listed[$name])) {
                $listed[$name] = true;
                $groups[$under($one)] ??= [Str::ucfirst($one->label), []];
                $groups[$under($one)][1][] = self::option($name, $held, $subjects, $owners[$under($one)] ?? null);
            }
        }
        $stale = array_filter($record === null ? [] : self::names($record), fn (string $name): bool => ! isset($listed[$name]));
        if ($stale !== []) {
            $groups[] = [__('No longer checked'), array_map(fn (string $name): Option => self::option($name, $held, $subjects), $stale)];
        }
        $options = Options::make();
        foreach ($groups as [$label, $offered]) {
            $options->group($label, $offered);
        }

        return $options;
    }

    /** @param array<string, string> $subjects */
    private static function option(string $name, Held $held, array $subjects, ?string $own = null): Option
    {
        $option = Option::make($name, self::label($name, $subjects, $own))->description($name);

        return $held->has($name) ? $option : $option->disabled();
    }

    /**
     * "Edit" for `PostPolicy::update` under the posts and "Edit posts" elsewhere.
     *
     * @param  array<string, string>  $subjects
     */
    private static function label(string $name, array $subjects, ?string $own): string
    {
        [$owner, $method] = [...explode('::', $name, 2), null];
        if ($method === null) {
            return $name;
        }
        if (! self::isUsual($method)) {
            return Str::ucfirst(str_replace('_', ' ', $method));
        }
        [$alone, $about] = self::USUAL[$method];

        return $owner === $own ? __($alone) : __($about, [
            'subject' => $subjects[$owner] ?? Str::snake(Str::chopEnd($owner, 'Policy'), ' '),
        ]);
    }

    private static function isUsual(string $method): bool
    {
        return isset(self::USUAL[$method]);
    }

    /** @return list<string> */
    private static function names(Role $role): array
    {
        return array_values($role->permissions->map(fn (Model $permission): string => $permission->getAttribute('name'))->sort()->all());
    }
}
