<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Console\InstallCommand;
use Halogen\PanelDefinition;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Schema;

/** @internal */
final readonly class ActivityProblems
{
    public function __construct(private Gate $gate) {}

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function declared(PanelDefinition $panel, array $resources): array
    {
        $problems = [];
        foreach ($resources as $class => $resource) {
            if ($resource->lens() === null && $resource->isRestorable() && ($panel->activityLog === null || ! $resource->hasActivityLog())) {
                $problems[] = "{$class}::isRestorable() puts back what the activity log keeps, and nothing logs the resource: call activityLog() on the panel.";
            }
        }
        foreach (['activityLogPageFor' => $panel->activityLog?->ability, 'activityLogExportFor' => $panel->activityLog?->exportAbility] as $setter => $ability) {
            if ($ability !== null && ! $this->gate->has($ability)) {
                $problems[] = "{$setter}(): no gate has the ability [{$ability}].";
            }
        }

        return $problems;
    }

    /** @return list<string> */
    public function migrated(PanelDefinition $panel): array
    {
        if ($panel->activityLog === null) {
            return [];
        }
        $model = new ($panel->activityLog->model);

        $schema = Schema::connection($model->getConnectionName());

        return match (true) {
            ! $schema->hasTable($model->getTable()) => ["The activity log keeps its entries in [{$model->getTable()}], which the database lacks: ".InstallCommand::publishing($panel, 'activity-log')],
            ! $schema->hasColumn($model->getTable(), 'record_title') => ["The table [{$model->getTable()}] of the activity log has no column [record_title], so the panel's writes fail: add it with a migration, as the upgrade guide to 0.8 shows, and migrate."],
            default => [],
        };
    }
}
