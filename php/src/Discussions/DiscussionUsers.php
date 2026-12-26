<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Dialect;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The users of the panel's guard, whom a message may mention. Ask `DiscussionAccess` which of them read the discussion.
 *
 * @internal
 */
final readonly class DiscussionUsers
{
    public function __construct(private PanelDefinition $panel) {}

    /**
     * @param  array<int|string>  $keys
     * @return list<Model&Authenticatable> Those that exist.
     */
    public function find(array $keys): array
    {
        $query = $this->query();
        $model = $query->getModel();
        $keys = array_filter($keys, fn (int|string $key): bool => Conditions::takesKey($model, $model->getKeyName(), $key));

        return $keys === [] ? [] : $this->read($query->whereKey(array_values($keys)));
    }

    /** @return list<Model&Authenticatable> */
    public function search(string $term, int $limit): array
    {
        $columns = $this->panel->collaboration->discussions->search ?? [];
        $query = $this->query()->limit($limit);
        if ($term !== '') {
            $query->where(function (Builder $query) use ($columns, $term): void {
                foreach ($columns as $column) {
                    Dialect::whereContains($query, $column, $term, 'or');
                }
            });
        }

        return $this->read($query);
    }

    public static function keyOf(Authenticatable $user): string
    {
        $key = $user->getAuthIdentifier();

        return is_scalar($key) ? (string) $key : throw new LogicException($user::class.' has no key.');
    }

    /** @return class-string<Model&Authenticatable>|null */
    public static function modelOf(PanelDefinition $panel): ?string
    {
        $provider = config("auth.guards.{$panel->guard}.provider");
        $model = is_string($provider) ? config("auth.providers.{$provider}.model") : null;

        return is_string($model) && is_a($model, Model::class, true) && is_a($model, Authenticatable::class, true) ? $model : null;
    }

    /** @return Builder<Model&Authenticatable> */
    private function query(): Builder
    {
        $model = self::modelOf($this->panel) ?? throw new LogicException("The users of the [{$this->panel->id}] panel are no Eloquent models, and a discussion needs them.");

        return $model::query();
    }

    /**
     * @param  Builder<Model&Authenticatable>  $query
     * @return list<Model&Authenticatable>
     */
    private function read(Builder $query): array
    {
        return array_values($query->orderBy($query->getModel()->getQualifiedKeyName())->get()->all());
    }
}
