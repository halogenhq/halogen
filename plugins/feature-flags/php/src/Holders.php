<?php

declare(strict_types=1);

namespace Halogen\FeatureFlags;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\RecordLinks;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Collection;
use Illuminate\Support\Lottery;
use Illuminate\Support\Str;
use Laravel\Pennant\Contracts\FeatureScopeable;
use Laravel\Pennant\Contracts\FeatureScopeSerializeable;
use Laravel\Pennant\Feature;
use Laravel\Pennant\GlobalScope;
use LogicException;

/** The records that flags are on or off for, of the models that the plugin's `featureScope()` names. */
final readonly class Holders
{
    private const int MOST_FOUND = 50;

    public function __construct(private FeatureFlags $plugin) {}

    /** Whether the flag's rule takes a record of the model. One that names no type takes any. */
    public function accepts(string $flag, string $model): bool
    {
        return $this->takes($flag, new $model);
    }

    /** Whether the flag can be on for the whole application, as `Feature::globally()` checks it. */
    public function acceptsApplication(string $flag): bool
    {
        return $this->takes($flag, new GlobalScope);
    }

    /** @return list<string> What the records are called that the flag can be on for. */
    public function labels(string $flag): array
    {
        $accepted = array_filter($this->plugin->scopes, fn (Column $column): bool => $this->accepts($flag, $column->model()));

        return array_values(array_map(fn (Column $column): string => mb_ucfirst($this->resource($column->model())->modelLabel()), $accepted));
    }

    /** @return array<string, string> The titles of the records that the user finds by a scope's column, by what names each in the picker. */
    public function search(string $text): array
    {
        $found = [];
        foreach ($this->plugin->scopes as $at => $column) {
            $found += $this->options($at, $this->found($column, $text));
        }

        return array_slice($found, 0, self::MOST_FOUND);
    }

    /** @return list<string> The same records as Pennant stores them. */
    public function scopes(string $text): array
    {
        $scopes = [];
        foreach ($this->plugin->scopes as $column) {
            $prefix = $this->prefix($column->model());
            foreach ($prefix === null ? [] : $this->of($column->model(), $this->found($column, $text)) as $holder) {
                $scopes[] = $prefix.$holder->key;
            }
        }

        return $scopes;
    }

    /**
     * @param  list<string>  $options
     * @return array<string, string>
     */
    public function titles(array $options): array
    {
        $titles = [];
        foreach ($options as $option) {
            [$at, $key] = $this->parsed($option);
            $titles += $at === null ? [] : $this->options($at, [$key]);
        }

        return $titles;
    }

    /** The record that the user picked, if they may view it. */
    public function picked(string $option): ?Holder
    {
        [$at, $key] = $this->parsed($option);

        return $at === null ? null : $this->of($this->plugin->scopes[$at]->model(), [$key])[$key] ?? null;
    }

    /**
     * Those of the records behind the keys that Pennant stores, such as `App\Models\User|42`, that the user may view.
     *
     * @param  Collection<int, string>  $scopes
     * @return array<string, Holder> By the stored key.
     */
    public function named(Collection $scopes): array
    {
        $named = [];
        foreach ($this->plugin->scopes as $column) {
            $model = $column->model();
            $prefix = $this->prefix($model);
            if ($prefix === null) {
                continue;
            }
            $keys = $scopes->filter(fn (string $scope): bool => str_starts_with($scope, $prefix))->map(fn (string $scope): string => Str::after($scope, $prefix));
            foreach ($this->of($model, array_values($keys->all())) as $key => $holder) {
                $named[$prefix.$key] = $holder;
            }
        }

        return $named;
    }

    public function record(Holder $holder): ?Model
    {
        return $this->resource($holder->model)->scopedQuery()->find($holder->key);
    }

    /**
     * @param  Column<Model, *>  $column
     * @return list<string>
     */
    private function found(Column $column, string $text): array
    {
        $records = $this->resource($column->model())->scopedQuery()->orderBy($column->name())->limit(self::MOST_FOUND);
        $keys = ($text === '' ? $records : $records->whereLike($column->name(), "%{$text}%"))->pluck((new ($column->model()))->getQualifiedKeyName());

        return array_values(array_map(strval(...), $keys->all()));
    }

    /**
     * What Pennant writes before a record's key, or null for a model that writes a scope of its own, which doesn't say the record.
     *
     * @param  class-string<Model>  $model
     */
    private function prefix(string $model): ?string
    {
        return is_a($model, FeatureScopeSerializeable::class, true) || is_a($model, FeatureScopeable::class, true) ? null : Feature::serializeScope(new $model);
    }

    /**
     * @param  class-string<Model>  $model
     * @param  list<string>  $keys
     * @return array<array-key, Holder>
     */
    private function of(string $model, array $keys): array
    {
        // PostgreSQL compares a number with nothing else.
        $keys = (new $model)->getKeyType() === 'int' ? array_filter($keys, fn (string $key): bool => filter_var($key, FILTER_VALIDATE_INT) !== false) : $keys;
        if ($keys === []) {
            return [];
        }
        $holders = [];
        // The panel makes its resources outside a request too, where nobody reads records.
        foreach (app(RecordLinks::class)->of($model, array_values($keys)) as $key => $link) {
            $holders[$key] = new Holder($model, (string) $key, $link);
        }

        return $holders;
    }

    /**
     * @param  list<string>  $keys
     * @return array<string, string>
     */
    private function options(int $at, array $keys): array
    {
        $options = [];
        foreach ($this->of($this->plugin->scopes[$at]->model(), $keys) as $key => $holder) {
            // Several models can have a record of the same title.
            $options["{$at}|{$key}"] = count($this->plugin->scopes) === 1 ? $holder->link->title : "{$holder->link->title} ({$holder->link->modelLabel})";
        }

        return $options;
    }

    /** @return array{int, string}|array{null, null} */
    private function parsed(string $option): array
    {
        [$at, $key] = [Str::before($option, '|'), Str::after($option, '|')];

        return ctype_digit($at) && isset($this->plugin->scopes[(int) $at]) ? [(int) $at, $key] : [null, null];
    }

    private function takes(string $flag, object $scope): bool
    {
        $rule = Feature::instance($flag);

        return Feature::isResolverValidForScope($rule instanceof Closure || $rule instanceof Lottery ? $rule : $rule::class, $scope);
    }

    /**
     * @param  class-string<Model>  $model
     * @return \Halogen\Resource<Model>
     */
    private function resource(string $model): Resource
    {
        return $this->plugin->resourceOf($model)
            ?? throw new LogicException("featureScope() of the [feature-flags] plugin names {$model}, which no resource of the panel lists. Add one, whose policy says whom the user may find.");
    }
}
