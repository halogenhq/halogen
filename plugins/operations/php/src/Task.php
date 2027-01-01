<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Carbon\CarbonImmutable;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;
use LogicException;

/**
 * Work that the application names and its staff starts. Its action is the application's own `Action` on it.
 *
 * @property string $name The name of the task's action.
 * @property string $label
 * @property string|null $description What the action's confirmation says.
 * @property RunOutcome|null $outcome
 * @property CarbonImmutable|null $last_run_at
 * @property string|null $started_by
 * @property array<mixed> $runs The newest, on the task's own page alone. Each is a `TaskRun`.
 */
final class Task extends Model
{
    public $incrementing = false;

    protected $primaryKey = 'name';

    protected $keyType = 'string';

    protected $guarded = [];

    /** @param class-string<Action<self, *>> $action */
    public static function of(string $action): self
    {
        $definition = app($action)->definition(new Definition);
        if (! $definition->isQueued) {
            throw new LogicException("The task {$action} runs in the request that starts it, and the Tasks page follows a queued one: add queued() or queue() to its definition.");
        }
        $name = $definition->name ?? Str::lower((string) preg_replace('/(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])/', '-', class_basename($action)));

        return new self([
            'name' => $name,
            'label' => $definition->label ?? Str::ucfirst(str_replace('-', ' ', $name)),
            'description' => $definition->modalDescription,
        ]);
    }

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['outcome' => RunOutcome::class, 'last_run_at' => 'immutable_datetime', 'runs' => 'array'];
    }
}
