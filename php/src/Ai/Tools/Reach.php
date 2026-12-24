<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BuiltinAction;
use Halogen\Action\ResourceAction;
use Halogen\Ai\Program;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Server;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\GlobalSearch\Palette;
use Halogen\Http\ActionSchema;
use Halogen\Http\NestedResources;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\InsufficientScope;
use Halogen\Records\ProgramActions;
use Halogen\Records\ProgramGate;
use Halogen\Records\ProgramRelations;
use Halogen\Relations\RegisteredManager;
use Halogen\Resource;
use Halogen\Schema\AiScope;
use Halogen\Tenancy\Subscription;
use Illuminate\Database\Eloquent\Model;

/**
 * What the program of a call reaches: what each resource opens, within the token's grant and the user's policies.
 *
 * @internal
 */
final class Reach
{
    /** @var array<string, Exposed>|null By slug. */
    private ?array $resources = null;

    /** @var list<class-string<ResourceAction<*, *>>> */
    public readonly array $panelActions;

    /** @param list<class-string<ResourceAction<*, *>>>|null $panelActions Those that the caller opens, or null for the MCP server's. */
    public function __construct(
        public readonly Program $program,
        PanelDefinition $panel,
        private readonly PanelResources $registered,
        private readonly NestedResources $nested,
        private readonly ResourceAccess $access,
        private readonly ProgramGate $gate,
        private readonly ProgramActions $actions,
        private readonly ProgramRelations $relations,
        private readonly ActionSchema $schema,
        private readonly Palette $palette,
        private readonly Subscription $subscription,
        ?array $panelActions = null,
    ) {
        $this->panelActions = $panelActions ?? $panel->programs->actionsOf(Server::Mcp);
    }

    /** @return array<string, array{PageResource, BoundAction}> */
    public function openedOfPanel(): array
    {
        return $this->actions->openedOfPanel($this->panelActions);
    }

    /** @return array<string, Exposed> Those that open anything to AI clients, by slug. */
    public function resources(): array
    {
        if ($this->resources === null) {
            $this->resources = [];
            foreach ($this->registered->programs(Server::Mcp) as $resource) {
                if (! $resource instanceof PageResource && $resource->lens() === null) {
                    $this->resources[$resource->slug()] = $this->at($resource);
                }
            }
        }

        return $this->resources;
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function at(Resource $resource): Exposed
    {
        return new Exposed($resource, $resource->resolveAi(), $this->program);
    }

    /** Whether the operation is open here before anyone names a record. */
    public function can(Exposed $at, ProgramOperation $operation): bool
    {
        return $at->grants($operation) && $this->subscription->opens($at->resource) && $this->access->allows($at->resource, $operation->ability(false));
    }

    /**
     * The resource of a call, whose policy each operation asks. One under a parent needs the parent's key, since without it
     * the call would read every parent's.
     *
     * @throws InsufficientScope
     * @throws ToolError
     */
    public function target(Arguments $asked, ProgramOperation $operation): Exposed
    {
        $slug = $asked->required('resource');
        $at = $this->resources()[$slug] ?? null;
        if ($at === null || ! $at->access->opens($operation)) {
            throw ToolError::unknownResource($slug);
        }
        $this->gate->open($at, $operation);
        $owner = $at->resource->parentResource();
        $parent = $asked->text('parent');
        if ($owner === null) {
            return $parent === null ? $at : throw new ToolError('invalid', "`{$slug}` isn't nested under another resource's records: send no `parent`.");
        }
        if ($parent === null) {
            throw new ToolError('invalid', "`{$slug}` holds the records of one `{$owner->slug()}` record at a time: name its key in `parent`.");
        }
        $bound = $this->registered->bind($this->nested->under($at->resource, $parent));

        /** @var \Halogen\Resource<Model> $resource */
        $resource = $this->registered->get($bound);

        return $this->at($resource);
    }

    /** @param \Halogen\Resource<Model>|null $resource */
    public function describes(?Resource $resource): bool
    {
        $at = $resource === null ? null : $this->resources()[$resource->slug()] ?? null;

        return $at !== null && $this->program->grant->covers(AiScope::Read, $at->resource->slug()) && $this->access->shares($at->resource);
    }

    /** @throws InsufficientScope */
    public function described(string $slug): Exposed
    {
        $at = $this->resources()[$slug] ?? throw ToolError::unknownResource($slug);
        if (! $this->program->grant->covers(AiScope::Read, $slug)) {
            throw new InsufficientScope($this->program->grant->needed(AiScope::Read, $slug));
        }
        $this->subscription->authorize($at->resource);
        $this->access->authorize($at->resource, 'viewAny');

        return $at;
    }

    /** @return list<Tool> Those that apply to the resource. */
    public function tools(Exposed $at): array
    {
        return array_values(array_filter(Tool::cases(), fn (Tool $tool): bool => match (true) {
            $tool === Tool::DescribeResources => $this->describes($at->resource),
            $tool === Tool::SearchRecords => isset($this->searched()[$at->resource->slug()]),
            $tool === Tool::RunAction => $this->actions($at) !== [] || $this->relations($at) !== [],
            default => ($operation = $tool->operation()) !== null && $this->can($at, $operation),
        }));
    }

    /**
     * Those whose records a search finds. One under a parent is read through it, which a result doesn't name.
     *
     * @return array<string, array{Exposed, GlobalSearch}> By slug, in the order of the panel's own search.
     */
    public function searched(): array
    {
        $searched = [];
        foreach ($this->palette->searched() as [$resource, $declared]) {
            $at = $this->resources()[$resource->slug()] ?? null;
            if ($at !== null && $resource->parentResource() === null && $this->can($at, ProgramOperation::ViewAny)) {
                $searched[$resource->slug()] = [$at, $declared];
            }
        }

        return $searched;
    }

    /** @return array<string, BoundAction> By name. What an action asks of its own runs with it. */
    public function actions(Exposed $at): array
    {
        return $this->can($at, ProgramOperation::Run) ? $this->actions->opened($at) : [];
    }

    /** @return list<RegisteredManager> */
    public function relations(Exposed $at): array
    {
        return $this->can($at, ProgramOperation::Relate)
            ? array_values(array_filter($this->relations->managers($at), fn (RegisteredManager $manager): bool => $this->subscription->opens($this->relations->relatedBy($at, $manager->name))))
            : [];
    }

    /** @return array<string, array{PageResource, BoundAction}> Those of no resource that the user may run, by name. */
    public function panelActions(): array
    {
        return $this->program->grant->covers(AiScope::Actions, null) ? array_filter(
            $this->openedOfPanel(),
            fn (array $opened): bool => $this->access->shares($opened[0]) && $this->access->answers($opened[0], $opened[1], null)->allowed(),
        ) : [];
    }

    /**
     * Whether the user confirms a program's run of the action: it destroys what it runs on, or the panel asks about it.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public function confirms(Resource $resource, BoundAction $action): bool
    {
        return self::destroys($action) || $this->schema->one($resource, $action)->requiresConfirmation;
    }

    /** @param \Halogen\Resource<*> $resource */
    public function labelOf(Resource $resource, BoundAction $action): string
    {
        return $this->schema->one($resource, $action)->label;
    }

    public static function destroys(BoundAction $action): bool
    {
        return $action->definition instanceof BuiltinAction
            ? array_any(['delete', 'force-delete', 'detach', 'dissociate'], $action->isBuiltin(...))
            : $action->own()->isDestructive ?? false;
    }

    public static function runsOn(BoundAction $action): string
    {
        return match ($action->kind) {
            ActionKind::Record => 'record',
            ActionKind::Bulk => 'records',
            default => 'resource',
        };
    }
}
