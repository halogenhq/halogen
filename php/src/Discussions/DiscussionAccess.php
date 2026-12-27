<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Closure;
use Halogen\Accounts\EmailVerification;
use Halogen\Action\Page;
use Halogen\Broadcasting\Channels;
use Halogen\Eloquent\Trash;
use Halogen\Http\PageResource;
use Halogen\Http\PanelAccess;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Membership;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use LogicException;

/**
 * Who reads a discussion, and who posts in it. Each answer is the policy's of the record as it is now.
 *
 * @internal
 */
final readonly class DiscussionAccess
{
    public function __construct(
        private PanelDefinition $panel,
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordValues $values,
        private CurrentTenant $tenant,
        private PanelAccess $admission,
        private EmailVerification $verification,
        private Membership $membership,
    ) {}

    /** @param Resource<*> $resource */
    public static function has(PanelDefinition $panel, Resource $resource): bool
    {
        return $panel->collaboration->discussions !== null && $resource->hasDiscussions();
    }

    /**
     * The discussion of a record, or null for a user who can open neither of its pages.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function ofRecord(Resource $resource, Model $record): ?DiscussionContext
    {
        if (! self::has($this->panel, $resource) || $resource instanceof PageResource || Trash::holds($record)) {
            return null;
        }
        $verb = match (true) {
            $this->access->opens($resource, Page::View, $record) => 'show',
            ! $resource->isSimple() && $this->access->opens($resource, Page::Edit, $record) => 'edit',
            default => null,
        };
        if ($verb === null) {
            return null;
        }
        $key = RecordKey::of($record->getKey());

        return new DiscussionContext(
            $this->panel->address(),
            $resource->path(),
            (string) $key,
            $this->values->title($resource, $record) ?? (string) RecordKey::of($record->getRouteKey()),
            $this->resources->url($resource, $verb, $record, isAbsolute: $this->panel->host() !== null),
            $this->resources->url($resource, 'discussion.index', $record),
            $this->channels()?->record($resource->path(), $key),
            $this->access->discusses($resource, $record),
            $this->access->moderates($resource, $record),
            $this->panel->assistant === null ? null : DiscussionFields::labels($resource),
        );
    }

    /** The discussion of a page, which each tenant has its own of. Whoever opens the page reads it and posts in it. */
    public function ofPage(PageResource $page): ?DiscussionContext
    {
        if (! self::has($this->panel, $page) || ! $this->access->allows($page, 'viewAny')) {
            return null;
        }
        $tenant = $this->tenant->get();

        return new DiscussionContext(
            $this->panel->address(),
            $page->path(),
            $tenant === null ? '' : (string) RecordKey::of($tenant->getKey()),
            $page->page->title(),
            $this->resources->url($page, 'index', isAbsolute: $this->panel->host() !== null),
            $this->resources->url($page, 'discussion.index'),
            $this->channels()?->resource($page->path()),
            true,
            $this->access->moderates($page),
        );
    }

    /** The discussion that a message was posted in, as the user of the request reaches it now. */
    public function at(string $type, string $key): ?DiscussionContext
    {
        $page = array_find($this->resources->pages(), fn (PageResource $page): bool => $page->path() === $type);
        if ($page !== null) {
            $context = $this->ofPage($page);

            return $context?->key === $key ? $context : null;
        }
        $found = $this->recordAt($type, $key);

        return $found === null ? null : $this->ofRecord(...$found);
    }

    /** @return array{\Halogen\Resource<Model>, Model}|null What a message was posted about, among the records that the user reaches. */
    public function recordAt(string $type, string $key): ?array
    {
        $resource = array_find($this->resources->all(), fn (Resource $resource): bool => $resource->parentResource() === null && $resource->path() === $type);
        $query = $resource?->scopedQuery();
        $record = $query === null ? null : RecordQuery::whereKeyIs($query, $query->getModel()->getKeyName(), $key)->first();

        return $resource === null || $record === null ? null : [$resource, $record];
    }

    /** Whether the user is let into the panel and its tenant. */
    public function admits(Authenticatable $user): bool
    {
        $tenant = $this->tenant->get();

        return $this->admission->admits($user) && ! $this->verification->holds($user)
            && ($this->panel->tenant === null || $tenant !== null && $this->membership->find($user, $this->panel->tenancy->keyOf($tenant)) !== null);
    }

    /**
     * @param  list<Model&Authenticatable>  $users
     * @param  int|null  $limit  How many to find at most.
     * @return list<Model&Authenticatable> Those who read the discussion.
     */
    public function readersOf(DiscussionContext $context, array $users, ?int $limit = null): array
    {
        $readers = [];
        foreach ($users as $user) {
            if ($limit !== null && count($readers) >= $limit) {
                break;
            }
            if ($this->as($user, fn (): bool => $this->admits($user) && $this->at($context->type, $context->key) !== null)) {
                $readers[] = $user;
            }
        }

        return $readers;
    }

    /**
     * Asks as another user, since a resource's `query()` and a policy may read who is logged in.
     *
     * @template TResult
     *
     * @param  Closure(): TResult  $ask
     * @return TResult
     */
    private function as(Authenticatable $user, Closure $ask): mixed
    {
        $guard = Auth::guard($this->panel->guard);
        $member = $guard->user() ?? throw new LogicException('Only a user who logged in asks what another reads.');
        $guard->setUser($user);
        try {
            return $ask();
        } finally {
            $guard->setUser($member);
        }
    }

    private function channels(): ?Channels
    {
        return $this->panel->isBroadcasting ? Channels::of($this->panel, $this->tenant->get()) : null;
    }
}
