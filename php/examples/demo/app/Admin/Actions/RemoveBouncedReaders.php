<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Plural;
use App\Enums\SubscriberStatus;
use App\Models\Subscriber;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Tenancy\CurrentTenant;

/** @extends PageAction<NoInput> */
final class RemoveBouncedReaders extends PageAction
{
    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Subscriber::class;
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Remove bounced readers'))
            ->pastLabel(__('Removed bounced readers'))
            ->requiresConfirmation()
            ->modalDescription(__('The readers whose address bounced leave the mailing list for good.'));
    }

    public function handle(Input $input): ActionResult
    {
        $removed = Subscriber::query()
            ->where('publication_id', app(CurrentTenant::class)->get()?->getKey())
            ->where('status', SubscriberStatus::Bounced)
            ->toBase()
            ->delete();

        return ActionResult::success(Plural::of($removed, 'One bounced reader was removed.', ':count bounced readers were removed.'));
    }
}
