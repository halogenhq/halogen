<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Eloquent\Trash;
use Halogen\Notification;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\RedirectPage;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Action;
use Halogen\Schema\Status;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * What a write of a record leads to: the toast that names it, and its page. The write may take the record out of the
 * user's reach, whose pages are then a 404.
 *
 * @internal
 */
final readonly class SavedRecord
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RecordValues $values, private Undos $undos, private PanelDefinition $panel) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $left  The labels of the items that a copy goes without.
     */
    public function created(Resource $resource, Model $record, array $left = []): void
    {
        $toast = $this->linked($resource, 'resources.notifications.created', $record);
        if ($left !== []) {
            $title = $this->values->title($resource, $record);
            $items = implode(', ', $left);
            $toast->body($title === null
                ? Catalog::current()->message('resources.notifications.not_copied', ['items' => $items])
                : Catalog::current()->message('resources.notifications.copied_without', ['record' => $title, 'items' => $items]));
        }
        $resource->createdNotification($record, $toast)?->send();
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function saved(Resource $resource, Model $record): void
    {
        $resource->savedNotification($record, $this->linked($resource, 'resources.notifications.saved', $record))?->send();
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function linked(Resource $resource, string $message, Model $record): Notification
    {
        $toast = $this->about($resource, $message, $record);
        if (! $resource instanceof ManagedResource && $this->reaches($resource, $record) && $this->access->opens($resource, Page::View, $record)) {
            $toast->action(new Action(Catalog::current()->message('actions.view'), 'view', requiresConfirmation: false, url: $this->resources->url($resource, 'show', $record)));
        }

        return $toast;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model  $deleted  The record after its delete, which the trash may hold.
     */
    public function deleted(Resource $resource, Model $record, Model $deleted): void
    {
        $toast = $this->about($resource, 'resources.notifications.deleted', $record);
        (Trash::holds($deleted) ? $this->undos->offerRestore($resource, $toast, $record) : $toast)->send();
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function told(Resource $resource, string $message, Model $record): void
    {
        $this->about($resource, $message, $record)->send();
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function createdUrl(Resource $resource, Model $record): string
    {
        return $this->url($resource, $record, page: $resource->createPageRedirect($record) ?? $this->panel->createPageRedirect);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, string>  $query  What the record's page keeps.
     * @param  bool  $isPartial  Whether one section saved on its own or the page did by itself, whose user goes on with the form.
     */
    public function savedUrl(Resource $resource, Model $record, array $query, bool $isPartial): string
    {
        return $this->url($resource, $record, $query, $isPartial ? RedirectPage::Edit : $resource->editPageRedirect($record) ?? $this->panel->editPageRedirect);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, string>  $query  What the record's page keeps.
     */
    public function url(Resource $resource, Model $record, array $query = [], RedirectPage $page = RedirectPage::Edit): string
    {
        return match (true) {
            $page === RedirectPage::Index, ! $this->reaches($resource, $record) => $this->resources->url($resource, 'index'),
            $page === RedirectPage::View && $this->access->opens($resource, Page::View, $record) => $this->resources->url($resource, 'show', $record, $query),
            $this->access->opens($resource, Page::Edit, $record) => $this->resources->url($resource, 'edit', $record, $query),
            $this->access->opens($resource, Page::View, $record) => $this->resources->url($resource, 'show', $record, $query),
            default => $this->resources->url($resource, 'index'),
        };
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function about(Resource $resource, string $message, Model $record): Notification
    {
        $toast = Notification::make(Str::ucfirst(Catalog::current()->message($message, ['label' => $resource->modelLabel()])))->status(Status::Success);
        $title = $this->values->title($resource, $record);

        return $title === null || $title === '' ? $toast : $toast->body($title);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function reaches(Resource $resource, Model $record): bool
    {
        return $resource->reachedQuery()->whereKey($record->getKey())->exists();
    }
}
