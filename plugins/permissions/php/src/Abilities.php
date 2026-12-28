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
                if (self::usual($method) !== null) {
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
        if (! str_contains($name, '::')) {
            return $name;
        }
        [$owner, $method] = explode('::', $name, 2);
        $subject = $subjects[$owner] ?? Str::snake(Str::chopEnd($owner, 'Policy'), ' ');
        $words = self::usual($method, $subject);

        return $words === null ? Str::ucfirst(str_replace('_', ' ', $method)) : $words[$owner === $own ? 0 : 1];
    }

    /** @return array{string, string}|null The words of a method that most policies declare, under its own policy's heading and under another. */
    private static function usual(string $method, string $subject = ''): ?array
    {
        $about = ['subject' => $subject];

        return match ($method) {
            'view_any' => [__('List'), __('List :subject', $about)],
            'view' => [__('View'), __('View :subject', $about)],
            'create' => [__('Create'), __('Create :subject', $about)],
            'update' => [__('Edit'), __('Edit :subject', $about)],
            'delete' => [__('Delete'), __('Delete :subject', $about)],
            'restore' => [__('Restore'), __('Restore :subject', $about)],
            'force_delete' => [__('Delete permanently'), __('Delete :subject permanently', $about)],
            'export' => [__('Export'), __('Export :subject', $about)],
            'import' => [__('Import'), __('Import :subject', $about)],
            'reorder' => [__('Reorder'), __('Reorder :subject', $about)],
            'share_views' => [__('Share views'), __('Share views of :subject', $about)],
            default => null,
        };
    }

    /** @return list<string> */
    private static function names(Role $role): array
    {
        return array_values($role->permissions->map(fn (Model $permission): string => $permission->getAttribute('name'))->sort()->all());
    }
}
