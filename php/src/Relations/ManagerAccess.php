<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\Action\Page;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Illuminate\Database\Eloquent\Model;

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

        return $this->managers->bind($holder, $manager, $owner, $ability, $isViewing, $related);
    }
}
