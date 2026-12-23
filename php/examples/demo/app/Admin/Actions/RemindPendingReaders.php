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
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;
use Halogen\Tenancy\CurrentTenant;

/**
 * Mails the link that confirms their address again to every reader who hasn't opened the first. One reminder at a time, so
 * that no reader gets the link twice.
 *
 * @extends ResourceAction<Subscriber, NoInput>
 */
final class RemindPendingReaders extends ResourceAction
{
    protected string $model = Subscriber::class;

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Remind pending readers'))
            ->pastLabel(__('Reminded pending readers'))
            ->icon(Icon::MailCheck)
            ->requiresConfirmation()
            ->modalDescription(__("Each reader who hasn't confirmed their address gets the link again."))
            ->queue('mail')
            ->withoutOverlapping();
    }

    public function handle(Input $input): ActionResult
    {
        $pending = Subscriber::query()
            ->where('publication_id', app(CurrentTenant::class)->get()?->getKey())
            ->where('status', SubscriberStatus::Pending)
            ->get();
        $pending->each(fn (Subscriber $reader) => $reader->sendConfirmation());

        return ActionResult::success(Plural::of($pending->count(), 'One pending reader was reminded.', ':count pending readers were reminded.'));
    }
}
