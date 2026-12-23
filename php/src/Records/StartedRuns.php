<?php

declare(strict_types=1);

namespace Halogen\Records;

use Halogen\Ai\Program;
use Halogen\Ai\Server;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Runs\ProgramRuns;
use Halogen\Schema\Absent;
use Halogen\Schema\AiScope;
use Halogen\Schema\RunState;
use Halogen\Schema\RunStatus;
use Halogen\Tenancy\CurrentTenant;

/**
 * How a queued run goes, for a program of the user who started it.
 *
 * @internal
 */
final readonly class StartedRuns
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private CurrentTenant $tenant, private ProgramRuns $runs, private ProgramGate $gate) {}

    /** A run of another user, another tenant or a resource that the token doesn't cover is a 404. */
    public function status(Program $program, Server $server, string $id): RunStatus
    {
        $run = $this->runs->started($id) ?? abort(404);
        $tenant = $this->tenant->get();
        $user = $program->user->getAuthIdentifier();
        $isOwn = $run['panel'] === $this->panel->id && $run['tenant'] === ($tenant === null ? null : $this->panel->tenancy->keyOf($tenant)) && is_scalar($user) && $run['user'] === (string) $user;
        $resource = array_find($this->resources->all(), fn ($one): bool => $one->slug() === $run['slug']);
        abort_unless($isOwn && $resource !== null && array_any([AiScope::Read, AiScope::Actions], fn (AiScope $scope): bool => $program->grant->covers($scope, $run['slug'])), 404);
        $ended = $this->runs->ended($id);
        if ($ended === null) {
            return new RunStatus($run['action'], $id, $this->runs->progress($id), RunState::Queued);
        }
        $at = new Exposed($resource, $server->access($resource), $program);
        // The run's titles are of the resource with all of its columns.
        $showsTitles = $at->access->withheld === [] && ProgramActions::showsTitles($at, $this->gate);

        return new RunStatus($run['action'], $id, 100, $ended['isCancelled'] ? RunState::Cancelled : RunState::Finished, $run['keys'] === [] ? Absent::Property : ProgramActions::outcomes($ended['outcomes'], $run['keys'], $showsTitles));
    }
}
