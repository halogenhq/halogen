<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\DenialDisplay;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\NavigationBadge;
use Halogen\Schema\RecordActionState;
use Illuminate\Auth\Access\Response;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpFoundation\Response as Status;

/**
 * What each action shows of a record to its user. One without a state shows nowhere on it.
 *
 * @internal
 */
#[Scoped]
final readonly class ActionStates
{
    public function __construct(private ResourceAccess $access, private PanelResources $resources) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<BoundAction>  $actions
     * @return Map<RecordActionState>
     */
    public function of(Resource $resource, array $actions, ?Model $record, bool $isEditing = false): Map
    {
        $states = [];
        foreach ($actions as $action) {
            if ($action->kind !== ActionKind::Bulk) {
                $states[$action->name] = $this->state($resource, $action, $action->isOnRecords() || $action->kind === ActionKind::Form ? $record : null, $isEditing);
            }
        }

        return new Map(array_filter($states));
    }

    /**
     * The bulk actions that a selection of the record may run.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    public function bulk(Resource $resource, BoundActions $actions, Model $record): array
    {
        $allowed = array_filter($actions->all(), fn (BoundAction $action): bool => $action->kind === ActionKind::Bulk
            && $action->isVisible($record) && ! $action->isDisabled($record) && $this->access->answers($resource, $action, $record)->allowed());

        return array_map(fn (BoundAction $action): string => $action->name, array_values($allowed));
    }

    /**
     * The badges that the page's actions read once it shows, or null where the user sees no action that has one.
     *
     * @param  list<BoundAction>  $actions
     * @param  Map<RecordActionState>  $states
     * @return (Closure(): Map<NavigationBadge>)|null
     */
    public function badges(array $actions, Map $states): ?Closure
    {
        $badged = array_filter($actions, fn (BoundAction $action): bool => $action->pageBadge() !== null && isset($states->entries[$action->name]));

        return $badged === [] ? null : fn (): Map => new Map(array_filter(array_combine(
            array_map(fn (BoundAction $action): string => $action->name, $badged),
            array_map(fn (BoundAction $action): ?NavigationBadge => rescue($action->badge(...)), $badged),
        )));
    }

    /** What a policy wrote for the user of its denial. */
    public static function reason(Response $answer): ?string
    {
        return in_array($answer->status(), [null, Status::HTTP_FORBIDDEN], true) ? $answer->message() : null;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function state(Resource $resource, BoundAction $action, ?Model $record, bool $isEditing): ?RecordActionState
    {
        if (! $action->isVisible($record)) {
            return null;
        }
        $answer = $this->access->answers($resource, $action, $record);
        if ($answer->denied()) {
            return $this->denied($action, $answer, $record);
        }
        $shown = $action->definition;
        if ($shown instanceof UrlAction) {
            $url = $shown->url === null ? null : ($record === null ? ($shown->url)() : ($shown->url)($record));

            return ! is_string($url) || $url === '' || ! SafeUrl::isSafe($url) ? null : new RecordActionState(url: $url);
        }
        if ($action->isDisabled($record)) {
            return $this->styled($action, $record, ['disabled' => true]);
        }
        $patch = $action->own()?->optimisticOf;
        $version = $record !== null && ($action->isVersioned() || ($isEditing && $action->isBuiltin('delete'))) ? RecordVersion::shown($resource, $record) : null;

        return $this->styled($action, $record, [
            ...($record !== null && ! $resource instanceof ManagedResource && ($action->isBuiltin('edit') || $action->isBuiltin('view'))
                ? ['url' => $this->resources->url($resource, $action->name === 'edit' ? 'edit' : 'show', $record)]
                : []),
            ...($version !== null ? ['version' => $version] : []),
            ...($record !== null && $patch !== null ? ['optimistic' => new Map($patch($record, new Columns($resource->model()))->values)] : []),
        ]);
    }

    private function denied(BoundAction $action, Response $answer, ?Model $record): ?RecordActionState
    {
        $isForbidden = in_array($answer->status(), [null, Status::HTTP_FORBIDDEN], true);
        $message = self::reason($answer) ?? ($isForbidden ? $action->own()?->denialMessage : null);

        if ($message === null || $message === '') {
            return null;
        }

        return match ($action->own()?->denial) {
            DenialDisplay::Tooltip => $this->styled($action, $record, ['disabled' => true, 'tooltip' => $message]),
            DenialDisplay::Notification => $this->styled($action, $record, ['authorizationNotification' => $message]),
            default => null,
        };
    }

    /** @param array{authorizationNotification?: string, disabled?: true, optimistic?: Map<mixed>, tooltip?: string, url?: string, version?: string} $state */
    private function styled(BoundAction $action, ?Model $record, array $state): RecordActionState
    {
        $own = $record === null ? null : $action->own();

        return new RecordActionState(...[...$state, ...array_filter([
            'badge' => $own?->badgeOf === null ? null : ($own->badgeOf)($record),
            'color' => $own?->colorOf === null ? null : ($own->colorOf)($record),
            'icon' => $own?->iconOf === null ? null : ($own->iconOf)($record),
            'label' => $own?->labelOf === null ? null : ($own->labelOf)($record),
            // A denial's message tells why the trigger is off.
            'tooltip' => $state['tooltip'] ?? ($own?->tooltipOf === null ? null : ($own->tooltipOf)($record)),
        ], fn (mixed $value): bool => $value !== null)]);
    }
}
