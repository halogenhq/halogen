<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Closure;
use Halogen\Action\Page;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

/** @internal */
final readonly class ManagerAccess
{
    public function __construct(private PanelResources $resources, private RelationManagers $managers, private ResourceAccess $access) {}

    /**
     * The related records of an owner that the user reaches, once its policy and theirs let the user in.
     *
     * @param  string  $holder  The class of the owner's resource.
     * @param  string  $key  The owner's route key.
     * @param  bool  $isViewing  Whether the user reads them on the owner's View page, rather than changes them.
     */
    public function open(string $holder, string $key, string $relation, bool $isViewing = false): ManagedResource
    {
        $holder = $this->resources->get($holder);
        $manager = array_find($this->managers->of($holder), fn (RegisteredManager $one): bool => $one->name === $relation) ?? abort(404);
        // The related records of a manager's own page change for whoever may view their owner.
        $ability = $isViewing || $manager->isPage ? 'view' : 'update';
        abort_unless($manager->isPage || $manager->isShownOn($isViewing ? Page::View : Page::Edit), 404);
        /** @var Model $owner */
        $owner = RecordQuery::ofRoute($holder, $key, isInTrash: $ability === 'view')->firstOrFail();
        $this->access->authorize($holder, $ability, $owner);
        $related = $this->resources->ofModel($manager->related()) ?? abort(404);
        $this->access->authorize($related, 'viewAny');
        abort_unless($manager->manager->isVisible($owner), 404);

        return $this->managers->bind($holder, $manager, $owner, $ability, $isViewing && $manager->manager->isReadOnly(), $related);
    }

    /**
     * The manager as the owner's edit page has it, or as its View page does where that page alone offers the user what
     * the request is after.
     *
     * @param  Closure(ManagedResource): bool  $isOffered
     */
    public function offering(string $holder, string $key, string $relation, Closure $isOffered): ManagedResource
    {
        try {
            return $this->open($holder, $key, $relation);
        } catch (AuthorizationException|HttpExceptionInterface|ModelNotFoundException $refusal) {
            try {
                $viewed = $this->resources->get($holder)->hasViewPage() ? $this->open($holder, $key, $relation, isViewing: true) : throw $refusal;
            } catch (AuthorizationException|HttpExceptionInterface|ModelNotFoundException) {
                throw $refusal;
            }

            return $isOffered($viewed) ? $viewed : throw $refusal;
        }
    }
}
