<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\Page;
use Halogen\Http\EntityTag;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramRecords;
use Halogen\Records\ReadyRun;
use Illuminate\Database\Eloquent\Model;

/**
 * The pages whose address opens an action's own modal, where the user of a client that asks nothing confirms its run.
 *
 * @internal
 */
final readonly class PanelPages
{
    // How many records' keys an address holds.
    private const int MOST = 100;

    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private ResourceActions $actions) {}

    /** The page of an action on the record: the list, for an action of its rows, or else the record's page that has it. */
    public function ofRecord(Exposed $at, string $action, Model $record, ?string $version): ?string
    {
        $verb = match (true) {
            $this->panel->renderer === null => null,
            $this->has($this->actions->ofRows($at->resource)->all(), $action) => 'index',
            $at->resource->hasEditPage() && $this->has($this->actions->ofHeader($at->resource, Page::Edit)->all(), $action) => 'edit',
            $at->resource->hasViewPage() && $this->has($this->actions->ofHeader($at->resource, Page::View)->all(), $action) => 'show',
            default => null,
        };
        $names = ['action' => $action, 'record' => $record->getRouteKey(), ...($version === null ? [] : ['version' => EntityTag::of(ProgramRecords::key($record), $version)])];
        $own = $verb !== null || $this->panel->renderer === null ? null : array_find(
            $this->resources->recordPages(),
            fn (PageResource $page): bool => ($holder = $page->parentResource()) !== null && $holder::class === $at->resource::class && $this->has($this->actions->ofHeader($page, Page::Index)->all(), $action),
        );
        if ($own !== null) {
            return $this->resources->url($own->under($record), 'index', query: $names, isAbsolute: true);
        }

        return $verb === null ? null : $this->resources->url($at->resource, $verb, $verb === 'index' ? null : $record, $names, isAbsolute: true);
    }

    /** The page of an action on the list's selection, or on none. */
    public function ofRun(Exposed $at, ReadyRun $run): ?string
    {
        $isOnRecords = $run->action->kind === ActionKind::Bulk;
        if ($this->panel->renderer === null || count($run->keys) > self::MOST) {
            return null;
        }
        $name = $run->action->name;
        $versions = [];
        foreach ($run->versions as $key => $version) {
            $versions[$key] = EntityTag::of((string) $key, $version);
        }
        $names = ['action' => $name, ...($isOnRecords ? ['records' => $run->keys, ...($versions === [] ? [] : ['versions' => $versions])] : [])];
        $verb = match (true) {
            $this->has([...$this->actions->ofToolbar($at->resource)->all(), ...$this->actions->ofHeader($at->resource, Page::Index)->all()], $name) => 'index',
            ! $isOnRecords && $this->has($this->actions->ofHeader($at->resource, Page::Create)->all(), $name) => 'create',
            default => null,
        };

        return $verb === null ? null : $this->resources->url($at->resource, $verb, query: $names, isAbsolute: true);
    }

    /** The page whose header has the action. The user menu has no page of its own. */
    public function ofPage(PageResource $page, string $action): ?string
    {
        return $this->panel->renderer === null || $page->isPanelsOwn() ? null : $this->resources->url($page, 'index', query: ['action' => $action], isAbsolute: true);
    }

    /** @param array<BoundAction> $placed */
    private function has(array $placed, string $name): bool
    {
        return array_any($placed, fn (BoundAction $action): bool => $action->name === $name);
    }
}
